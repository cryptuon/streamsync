# AGENTS.md

Notes for coding agents (and humans) working on StreamSync, a Rust prototype of a decentralized Solana indexing network where staked operators race to answer queries.

## Commands

These match `.github/workflows/ci.yml`.

```sh
cargo check --workspace --all-targets   # type-check everything, including examples, tools, benches
cargo test --workspace                  # all tests (no network, no validator needed)
cargo test -p streamsync-node           # one crate
cargo clippy --workspace --all-targets  # informational in CI for now; do not add new warnings
```

The Solana 2.x client crates make the debug `target/` directory large. Setting `CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_PROFILE_TEST_DEBUG=0` (as CI does) keeps it smaller. Rust stable, edition 2021. `Cargo.lock` is not committed yet, so dependencies resolve fresh.

`rustfmt` is not enforced yet; most files are not formatted. Do not reformat files you are not otherwise changing.

## Layout

- `src/`: the `streamsync-node` crate (binary `streamsync` plus library).
  - `node.rs`, `main.rs`, `config.rs`: node lifecycle and CLI.
  - `query_router.rs`: query routing and the racing competition (`execute_racing_query`).
  - `gateway.rs`: HTTP payment gateway (Solana and Stripe payment checks, replay protection).
  - `settlement.rs`: batches micro-rewards for on-chain settlement. Submission to Solana is not implemented; it fails closed.
  - `wallet_manager.rs`: wallet registration and ownership checks. Deposit verification is not implemented; it fails closed.
  - `economics.rs`, `revenue_sharing.rs`, `rate_limiter.rs`, `node_specializations.rs`, `light_client.rs`, `consensus.rs`.
- `core-libraries/`: workspace libraries
  - `networking-core`: gossip, peer discovery, NNG transport
  - `sharding-core`: consistent hash ring, rebalancing, replication, health
  - `consensus-core`: BFT-style prepare/commit/view-change engine
  - `distributed-duckdb`: query planner and racing coordinator. DuckDB is not linked yet; shard execution is simulated.
  - `solana-indexer`: RPC client wrapper. `get_block` currently returns placeholder blocks.
  - `idl-sync`, `program-parser`, `storage-core`, `zk-reconstruction` (heuristic reconstruction; no zero-knowledge proofs despite the name).
- `programs/strm-token/`: Anchor 0.30 program for staking and reward settlement. Not in the Cargo workspace, not built in CI, never deployed.
- `examples/`, `tools/`: demo and data-collection binaries. Some call live Solana RPC endpoints; do not run them in tests.
- `tests/` (top level): not part of any crate, so these files do not compile or run today.
- `docs/`: design docs and whitepaper. `documentation/`: the MkDocs site (docs.cryptuon.com/streamsync).

## Conventions

- Library crates use `thiserror` error types; the node crate uses `anyhow::Result`.
- Logging uses `tracing`.
- Money and security paths fail closed: if something cannot be verified, return an error or `false`, never a fabricated success.
- Add tests for behaviour changes. Tests must not need network access, a Solana validator or real keys.
- Never commit keypairs, `.env` files, API keys or `target/`.
- Keep GitHub Actions pinned by commit SHA, as in the existing workflow.

## Do not touch

- Latency and performance figures in `README.md`, `docs/` and `documentation/`. Do not add or change numbers (for example the sub-10ms target) without a reproducible benchmark in the repo.
- Token economics parameters (revenue splits, stake minimums) in docs or code unless the issue is about them.
- `.github/workflows/` beyond what your issue needs.
- Program IDs and `Anchor.toml` cluster settings. Never deploy to mainnet or use real wallets.

## Picking work

- Look for issues labelled [`agent-ready`](https://github.com/cryptuon/streamsync/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready): they name the files involved and list "Done when" criteria.
- All open work is on the roadmap board: https://github.com/orgs/cryptuon/projects/1
- Comment on the issue to claim it, keep the PR to one issue, and link it with `Fixes #N`.
- See `CONTRIBUTING.md` for the PR flow.
