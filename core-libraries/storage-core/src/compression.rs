use anyhow::{anyhow, Result};
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use tracing::debug;

use crate::config::CompressionType;

const STORED: u8 = 0;
const GZIP: u8 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressionStats {
    pub original_size: u64,
    pub compressed_size: u64,
    pub compression_ratio: f64,
    pub compression_time_ms: u128,
    pub decompression_time_ms: u128,
}

#[derive(Clone)]
pub struct CompressionEngine {
    algorithm: CompressionType,
    level: u32,
    max_decompressed_size: usize,
}

impl CompressionEngine {
    pub fn new(algorithm: CompressionType) -> Self {
        Self {
            algorithm,
            level: 6,
            max_decompressed_size: 64 * 1024 * 1024,
        }
    }

    /// Limit output when no exact size is supplied. Defaults to 64 MiB.
    pub fn with_max_decompressed_size(mut self, bytes: usize) -> Self {
        self.max_decompressed_size = bytes;
        self
    }

    fn ensure_supported(&self) -> Result<()> {
        match self.algorithm {
            CompressionType::None | CompressionType::Gzip => Ok(()),
            CompressionType::Zstd | CompressionType::Lz4 => Err(anyhow!(
                "Unsupported compression algorithm: {:?}",
                self.algorithm
            )),
        }
    }

    pub fn with_level(mut self, level: u32) -> Self {
        self.level = level;
        self
    }

    pub fn compress(&self, data: &[u8]) -> Result<(Vec<u8>, CompressionStats)> {
        let start_time = std::time::Instant::now();
        let original_size = data.len() as u64;

        self.ensure_supported()?;
        let compressed_data = if self.algorithm == CompressionType::Gzip && data.len() >= 100 {
            self.compress_gzip(data)?
        } else {
            let mut frame = Vec::with_capacity(data.len() + 1);
            frame.push(STORED);
            frame.extend_from_slice(data);
            frame
        };

        let compression_time = start_time.elapsed().as_millis();
        let compressed_size = compressed_data.len() as u64;
        let compression_ratio = if original_size > 0 {
            compressed_size as f64 / original_size as f64
        } else {
            1.0
        };

        debug!(
            "Compressed {} bytes to {} bytes (ratio: {:.2})",
            original_size, compressed_size, compression_ratio
        );

        Ok((
            compressed_data,
            CompressionStats {
                original_size,
                compressed_size,
                compression_ratio,
                compression_time_ms: compression_time,
                decompression_time_ms: 0,
            },
        ))
    }

    pub fn decompress(
        &self,
        data: &[u8],
        expected_size: Option<usize>,
    ) -> Result<(Vec<u8>, CompressionStats)> {
        let start_time = std::time::Instant::now();
        let compressed_size = data.len() as u64;

        self.ensure_supported()?;
        let (&tag, payload) = data
            .split_first()
            .ok_or_else(|| anyhow!("Missing compression header"))?;
        let limit = expected_size.unwrap_or(self.max_decompressed_size);
        let decompressed_data = match tag {
            STORED if payload.len() <= limit => payload.to_vec(),
            STORED => return Err(anyhow!("Stored size exceeds limit of {limit} bytes")),
            GZIP => self.decompress_gzip(payload, limit)?,
            _ => return Err(anyhow!("Unknown compression header: {tag}")),
        };

        let decompression_time = start_time.elapsed().as_millis();
        let original_size = decompressed_data.len() as u64;

        // Validate expected size if provided
        if let Some(expected) = expected_size {
            if decompressed_data.len() != expected {
                return Err(anyhow!(
                    "Decompressed size {} doesn't match expected size {}",
                    decompressed_data.len(),
                    expected
                ));
            }
        }

        debug!(
            "Decompressed {} bytes to {} bytes",
            compressed_size, original_size
        );

        Ok((
            decompressed_data,
            CompressionStats {
                original_size,
                compressed_size,
                compression_ratio: if original_size > 0 {
                    compressed_size as f64 / original_size as f64
                } else {
                    1.0
                },
                compression_time_ms: 0,
                decompression_time_ms: decompression_time,
            },
        ))
    }

    pub fn compress_json(&self, value: &serde_json::Value) -> Result<(Vec<u8>, CompressionStats)> {
        let json_bytes = serde_json::to_vec(value)?;
        self.compress(&json_bytes)
    }

    pub fn decompress_json(&self, data: &[u8]) -> Result<(serde_json::Value, CompressionStats)> {
        let (decompressed_data, stats) = self.decompress(data, None)?;
        let json_value = serde_json::from_slice(&decompressed_data)?;
        Ok((json_value, stats))
    }

    fn compress_gzip(&self, data: &[u8]) -> Result<Vec<u8>> {
        let mut encoder = GzEncoder::new(vec![GZIP], Compression::new(self.level));
        encoder.write_all(data)?;
        Ok(encoder.finish()?)
    }

    fn decompress_gzip(&self, data: &[u8], limit: usize) -> Result<Vec<u8>> {
        let mut decoder = GzDecoder::new(data).take((limit as u64).saturating_add(1));
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed)?;
        if decompressed.len() > limit {
            return Err(anyhow!("Decompressed size exceeds limit of {limit} bytes"));
        }
        Ok(decompressed)
    }

    pub fn estimate_compression_ratio(&self, sample_data: &[u8]) -> Result<f64> {
        // Take a sample of the data to estimate compression
        let sample_size = std::cmp::min(sample_data.len(), 1024);
        let sample = &sample_data[..sample_size];

        let (_, stats) = self.compress(sample)?;
        Ok(stats.compression_ratio)
    }
}

// Utility functions for batch compression
#[derive(Clone)]
pub struct BatchCompressor {
    engine: CompressionEngine,
    batch_size: usize,
}

impl BatchCompressor {
    pub fn new(algorithm: CompressionType, batch_size: usize) -> Self {
        Self {
            engine: CompressionEngine::new(algorithm),
            batch_size,
        }
    }

    pub async fn compress_records(&self, records: Vec<serde_json::Value>) -> Result<Vec<u8>> {
        // Serialize records to JSON array
        let json_data = serde_json::to_vec(&records)?;

        // Compress the serialized data
        let (compressed_data, stats) = self.engine.compress(&json_data)?;

        debug!(
            "Compressed {} records: {} -> {} bytes (ratio: {:.2})",
            records.len(),
            stats.original_size,
            stats.compressed_size,
            stats.compression_ratio
        );

        Ok(compressed_data)
    }

    pub async fn decompress_records(
        &self,
        compressed_data: &[u8],
    ) -> Result<Vec<serde_json::Value>> {
        // Decompress the data
        let (decompressed_data, _stats) = self.engine.decompress(compressed_data, None)?;

        // Deserialize from JSON array
        let records: Vec<serde_json::Value> = serde_json::from_slice(&decompressed_data)?;

        debug!("Decompressed {} records", records.len());
        Ok(records)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn roundtrip_bytes(data in proptest::collection::vec(any::<u8>(), 0..512)) {
            let prefixed = [b"\x1f\x8b".as_slice(), &data].concat();
            for algorithm in [CompressionType::None, CompressionType::Gzip] {
                let engine = CompressionEngine::new(algorithm);
                for input in [&data, &prefixed] {
                    let (frame, _) = engine.compress(input).unwrap();
                    let (decoded, _) = engine.decompress(&frame, Some(input.len())).unwrap();
                    prop_assert_eq!(&decoded, input);
                }
            }
        }
    }

    #[test]
    fn rejects_unsupported_algorithms() {
        for algorithm in [CompressionType::Zstd, CompressionType::Lz4] {
            let engine = CompressionEngine::new(algorithm);
            assert!(engine.compress(&[]).is_err());
            assert!(engine.compress(&[0; 100]).is_err());
            assert!(engine.decompress(&[0], None).is_err());
        }
    }

    #[test]
    fn rejects_invalid_frames() {
        let engine = CompressionEngine::new(CompressionType::Gzip);
        assert!(engine.decompress(&[], None).is_err());
        assert!(engine.decompress(&[2], None).is_err());
        assert!(engine.decompress(&[1], None).is_err());
    }

    #[test]
    fn stops_gzip_expansion_at_limit() {
        const LIMIT: usize = 1024 * 1024;
        let engine = CompressionEngine::new(CompressionType::Gzip);
        let (mut frame, _) = engine.compress(&vec![0; 10 * LIMIT]).unwrap();
        assert_eq!(frame[0], GZIP);
        let limited = engine.clone().with_max_decompressed_size(LIMIT);
        assert!(limited.decompress(&frame, None).is_err());
        let error = engine.decompress(&frame, Some(LIMIT)).unwrap_err();
        assert!(error.to_string().contains("exceeds limit"));

        // A bounded decoder stops before it can observe a missing gzip trailer.
        frame.truncate(frame.len() - 8);
        let error = engine.decompress(&frame, Some(LIMIT)).unwrap_err();
        assert!(error.to_string().contains("exceeds limit"));
    }

    #[test]
    fn respects_size_boundaries() {
        let engine = CompressionEngine::new(CompressionType::Gzip).with_max_decompressed_size(100);
        let (frame, _) = engine.compress(&[0; 100]).unwrap();
        assert_eq!(engine.decompress(&frame, None).unwrap().0.len(), 100);
        assert!(engine.decompress(&frame, Some(101)).is_err());
        assert!(engine.decompress(&[STORED; 102], None).is_err());
        assert_eq!(
            engine
                .decompress(&[STORED; 102], Some(101))
                .unwrap()
                .0
                .len(),
            101
        );
    }

    #[tokio::test]
    async fn test_compression_roundtrip() {
        let engine = CompressionEngine::new(CompressionType::Gzip);
        let original_data = b"Hello, world! This is some test data for compression.";

        let (compressed, compress_stats) = engine.compress(original_data).unwrap();
        let (decompressed, _decompress_stats) = engine
            .decompress(&compressed, Some(original_data.len()))
            .unwrap();

        assert_eq!(original_data.as_ref(), decompressed.as_slice());
        assert_eq!(compressed[0], STORED);
        assert_eq!(
            compress_stats.compressed_size,
            compress_stats.original_size + 1
        );
    }

    #[tokio::test]
    async fn test_json_compression() {
        let engine = CompressionEngine::new(CompressionType::Gzip);
        let json_data = serde_json::json!({
            "name": "test",
            "data": vec![1, 2, 3, 4, 5],
            "nested": {
                "key": "value"
            }
        });

        let (compressed, _stats) = engine.compress_json(&json_data).unwrap();
        let (decompressed, _stats) = engine.decompress_json(&compressed).unwrap();

        assert_eq!(json_data, decompressed);
    }

    #[tokio::test]
    async fn test_batch_compression() {
        let compressor = BatchCompressor::new(CompressionType::Gzip, 100);
        let records = vec![
            serde_json::json!({"id": 1, "name": "Alice"}),
            serde_json::json!({"id": 2, "name": "Bob"}),
            serde_json::json!({"id": 3, "name": "Charlie"}),
        ];

        let compressed = compressor.compress_records(records.clone()).await.unwrap();
        let decompressed = compressor.decompress_records(&compressed).await.unwrap();

        assert_eq!(records, decompressed);
    }
}
