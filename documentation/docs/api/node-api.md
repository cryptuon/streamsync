# Node API

Use the node's HTTP address (default `http://localhost:8080`) with the paths below.
All routes are read-only and require no authentication header. Responses are JSON.
If a component is unavailable, its endpoints return `"status": "disabled"`.
The examples use illustrative values.

## Health and status

### `GET /health`

Checks that the HTTP server responds.

```json
{
  "status": "healthy",
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

### `GET /status`

Shows which components the node has initialized.

```json
{
  "node_id": "5b940eff-7480-4bc5-81ca-f9fa4d22d3ab",
  "role": "indexer",
  "status": "running",
  "components": {
    "indexer": true,
    "storage": true,
    "consensus": false,
    "discovery": true,
    "query_router": true,
    "sharding": true
  },
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

### `GET /info`

Returns the node's identity, version and capabilities.

```json
{
  "node_id": "5b940eff-7480-4bc5-81ca-f9fa4d22d3ab",
  "role": "indexer",
  "version": "0.1.0",
  "capabilities": {
    "networking": true,
    "sharding": true,
    "api": true,
    "solana_indexing": true,
    "consensus": false
  }
}
```

## Indexing

### `GET /indexing/stats`

```json
{
  "status": "active",
  "transactions_indexed": 0,
  "blocks_indexed": 0,
  "last_indexed_slot": 0,
  "indexing_rate_per_second": 0.0,
  "errors_encountered": 0,
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

### `GET /indexing/latest`

Returns the last indexed slot and cumulative counts.

```json
{
  "status": "active",
  "last_indexed_slot": 0,
  "transactions_indexed": 0,
  "blocks_indexed": 0,
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

## Storage

### `GET /storage/stats`

If the statistics lookup fails, the response includes `"status": "error"`, an
`error` string and a timestamp.

```json
{
  "status": "active",
  "total_records": 0,
  "total_queries": 0,
  "storage_size_bytes": 0,
  "storage_size_mb": 0.0,
  "compression_ratio": 1.0,
  "uptime_seconds": 0,
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

### `GET /storage/query`

Returns sample SQL. This endpoint accepts no SQL input and executes no queries.

```json
{
  "status": "active",
  "message": "SQL examples only. Query execution is unavailable.",
  "example_queries": [
    "SELECT * FROM transactions WHERE success = true LIMIT 10",
    "SELECT COUNT(*) FROM blocks WHERE block_time > '2024-01-01'",
    "SELECT * FROM transactions WHERE slot = 12345"
  ],
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

## Consensus

### `GET /consensus/stats`

Returns proposal counts, view changes, leader status, average consensus time
and participants when consensus is enabled.

```json
{
  "status": "disabled",
  "message": "Consensus not enabled",
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

### `GET /consensus/status`

When enabled, the response includes the mode (`single-node` or `multi-node`),
current view, leader status and participant count.

```json
{
  "status": "disabled",
  "consensus_enabled": false,
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

## Peer discovery

### `GET /discovery/peers`

Each peer entry contains `peer_id`, `addresses`, `reputation` and `discovered_at`.
The peer list and topology endpoints count peers with reputation above 0.5 as active.

```json
{
  "status": "active",
  "total_peers": 0,
  "active_peers": 0,
  "peers": [],
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

### `GET /discovery/stats`

```json
{
  "status": "active",
  "total_peers_discovered": 0,
  "active_peers": 0,
  "failed_discovery_attempts": 0,
  "network_formation_time": null,
  "discovery_methods_active": 1,
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

### `GET /discovery/topology`

`node_count` is the number of discovered peers.

```json
{
  "status": "active",
  "node_count": 0,
  "active_peers": 0,
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

## Query routing

### `GET /query/router/stats`

```json
{
  "status": "active",
  "total_queries_routed": 0,
  "successful_queries": 0,
  "failed_queries": 0,
  "average_response_time_ms": 0.0,
  "active_targets": 0,
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

### `GET /query/router/targets`

Both target counts reflect the router's active targets.

```json
{
  "status": "active",
  "total_targets": 0,
  "available_targets": 0,
  "total_queries_routed": 0,
  "successful_queries": 0,
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

## Sharding

### `GET /shards/stats`

```json
{
  "status": "active",
  "total_nodes": 1,
  "healthy_nodes": 1,
  "virtual_nodes": 100,
  "replication_factor": 1,
  "timestamp": "2026-12-01T00:00:00+00:00"
}
```

## Planned

The node does not currently expose Prometheus metrics (`GET /metrics`),
direct peer management (`GET /peers`, `POST /peers`), administrative actions
(`POST /admin/shutdown`, `POST /admin/reload`) or WebSocket events (`/ws`).
