# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

No version has been tagged yet. StreamSync is pre-devnet: the coordination libraries are implemented and unit-tested; the data path and money path are not yet wired to Solana.

### Added

- Gossip and peer discovery (`networking-core`), hash-ring sharding with rebalancing and health checks (`sharding-core`), and BFT-style consensus (`consensus-core`).
- Racing query routing, where operators compete to answer each query.
- Behavioural IDL generation (`idl-sync`) and experimental compressed-account recovery (`zk-reconstruction`).
- Partial distributed SQL planning (`distributed-duckdb`) and a partial payment gateway (Solana and Stripe checks).
- GitHub Actions CI (check and test).

### Changed

- The `$STRM` token design was withdrawn; the project has no token.
- The sub-10ms SLA is stated as an unmeasured target.
- The project is MIT-licensed (was MIT OR Apache-2.0).

### Fixed

- `POST /api/v1/account/create` accepts only the `free` tier; paid or unknown tiers return HTTP 400 without creating an account (#59).
- When the estimated total is lowered below the number of keys already migrated, `Migration::progress` stays at `1.0` while `keys_migrated` and `total_keys` retain their raw values (#50).
- Request pricing clamps priority to `0.5..=2.0`, so a priority of -1 or lower no longer prices a paid request at zero or credits the user, and `charge_request` refuses a non-positive or non-finite total before it changes any balance, spending, usage or pending distribution (#61).
- Settlement never reports fake settlements or drops rewards.
- Benchmarks compile.

### Security

- Wallet ownership signatures are verified, and deposits fail closed.
- The gateway rejects replayed payment proofs and checks SPL token balance deltas.

[Unreleased]: https://github.com/cryptuon/streamsync/commits/main
