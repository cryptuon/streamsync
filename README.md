<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.svg">
    <img src=".github/assets/banner-light.svg" alt="StreamSync: decentralized Solana indexing where operators race to answer" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/cryptuon/streamsync/actions/workflows/ci.yml"><img src="https://github.com/cryptuon/streamsync/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <a href="#project-status"><img src="https://img.shields.io/badge/status-research%20prototype-orange" alt="Status: research prototype"></a>
  <img src="https://img.shields.io/badge/token-none-lightgrey" alt="Token: none">
  <img src="https://img.shields.io/badge/Solana-indexing-9945FF?logo=solana&logoColor=white" alt="Solana">
  <a href="https://github.com/cryptuon/streamsync/issues?q=is%3Aopen+label%3A%22good+first+issue%22"><img src="https://img.shields.io/github/issues/cryptuon/streamsync/good%20first%20issue?label=good%20first%20issues" alt="Good first issues"></a>
  <a href="https://github.com/cryptuon/streamsync/discussions"><img src="https://img.shields.io/github/discussions/cryptuon/streamsync" alt="Discussions"></a>
</p>

<p align="center">
  <a href="https://docs.cryptuon.com/streamsync/">Docs</a> ·
  <a href="https://streamsync.cryptuon.com/">Website</a> ·
  <a href="https://github.com/orgs/cryptuon/projects/1">Roadmap board</a> ·
  <a href="https://github.com/cryptuon/streamsync/discussions">Discussions</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="https://github.com/cryptuon/talent">Talent hub</a>
</p>

**Rust prototype of a decentralized Solana indexing network where staked operators race to answer queries.**

StreamSync is a design and partial implementation of a read layer for Solana in which 3-5 independent operators race
to answer each query, verifiers cross-check the answer, and rewards settle on Solana. It is for people who want to
work on decentralized indexing: distributed-systems engineers, Solana infra operators and DePIN researchers. The
coordination libraries (gossip, sharding, consensus, racing) are implemented and unit-tested, but **Solana ingestion
is a stub** (`get_block` returns placeholder blocks), so StreamSync does not index real chain data yet, and the
payment and settlement paths are not wired end to end. The design latency target (sub-10ms at the gateway) is
**not measured**: there is no end-to-end benchmark in this repo.

<p align="center"><img src=".github/assets/terminal.svg" alt="Terminal session: the consensus, sharding and networking test suites passing, and the stubbed get_block in solana-indexer" width="860"></p>

> **Active development.** APIs, schemas, and on-chain layouts may change between releases. Do not use it in
> production. Issues and PRs welcome.

## Project status

StreamSync is **pre-devnet**. Honest status by component:

| Component | Status | Notes |
|-----------|--------|-------|
| Gossip, peer discovery (`networking-core`) | Implemented | Unit-tested |
| Hash ring, rebalancing, health (`sharding-core`) | Implemented | Unit-tested |
| BFT-style consensus (`consensus-core`) | Implemented | Unit and integration tests |
| Racing competition (`src/query_router.rs`) | Implemented | Result match is plain JSON equality |
| Behavioural IDL generation (`idl-sync`) | Implemented | Unit-tested |
| Solana ingestion (`solana-indexer`) | **Stub** | `get_block` returns placeholder blocks; no real block or account ingestion yet |
| Distributed SQL (`distributed-duckdb`) | **Partial** | Planner and coordinator only; DuckDB not linked, shard execution simulated |
| Compressed-account recovery (`zk-reconstruction`) | Experimental | Pattern, Merkle and constraint-solving strategies; despite the name, no zero-knowledge proof system |
| Settlement/bond program (`programs/strm-token`) | Draft | Anchor 0.30, not in the Cargo workspace, not built in CI, never deployed, unaudited; slashing is admin-only. The token design it was written for has been withdrawn |
| Payment gateway (`src/gateway.rs`) | Partial | Solana and Stripe payment checks; in-memory state only; no query route yet ([#25](https://github.com/cryptuon/streamsync/issues/25)) |
| Settlement engine (`src/settlement.rs`) | **Simulated** | On-chain batch submission not implemented |
| Latency SLA (sub-10ms target) | **Not measured** | No end-to-end benchmark yet ([#5](https://github.com/cryptuon/streamsync/issues/5)) |

**Token:** none exists. The draft token code in this repo is not deployed and has no value. Whether StreamSync ever has a token is for the community to decide by consensus; any token would be earned, never sold.

The earlier $STRM token design has been withdrawn; see [docs/token-economics.md](docs/token-economics.md).

## How it works

Solid arrows exist in code; dashed arrows and boxes are stubs, simulations or planned wiring.

```mermaid
flowchart LR
    LC["Light client (src/light_client.rs)"] -. "no /api/v1/query route yet (#25)" .-> GW["Payment gateway (src/gateway.rs)"]
    GW -.-> QR["Query router: racing (src/query_router.rs)"]
    QR --> N1["Operator node 1"]
    QR --> N2["Operator node 2"]
    QR --> N3["Operator node 3"]
    N1 --> V["Verifiers cross-check the first answer"]
    N2 --> V
    N3 --> V
    V --> R["Winning answer and reward split"]
    R -.-> ST["Settlement batches (src/settlement.rs, simulated)"]
    ST -.-> PROG["strm-token program (programs/strm-token, draft)"]
    IDX["solana-indexer (stub: placeholder blocks)"] -.-> N1
    SC["storage-core"] --- N1
    NET["networking-core (gossip), sharding-core (hash ring), consensus-core"] --- N2
    DDB["distributed-duckdb (planner only, DuckDB not linked)"] -.-> QR
```

Each query goes to 3-5 racing nodes. In the design, the first correct response wins 70% of the payment and each
verifier earns 15%; if the latency target is missed the customer doesn't pay. The SLA is not yet enforced in code, and
the racing result match is plain JSON equality.

## Features

| Feature | Status | Link |
|---|---|---|
| Gossip protocol and peer discovery | ✅ works (unit-tested) | [`core-libraries/networking-core`](core-libraries/networking-core/) |
| Consistent hash ring, rebalancing, health | ✅ works (unit-tested) | [`core-libraries/sharding-core`](core-libraries/sharding-core/) |
| BFT-style consensus engine | ✅ works (unit and integration tests) | [`core-libraries/consensus-core`](core-libraries/consensus-core/) |
| Racing competition across 3-5 nodes | ✅ implemented (no unit tests yet) | [`src/query_router.rs`](src/query_router.rs) |
| Behavioural IDL generation | ✅ works (unit-tested) | [`core-libraries/idl-sync`](core-libraries/idl-sync/) |
| Paid query path: light client to gateway to nodes | 🚧 in progress | [#25](https://github.com/cryptuon/streamsync/issues/25) |
| Real Solana ingestion | 🚧 in progress (stub today) | [`core-libraries/solana-indexer`](core-libraries/solana-indexer/) |
| DuckDB-backed shard execution | 🚧 in progress (simulated) | [#6](https://github.com/cryptuon/streamsync/issues/6) |
| x402 payments at the gateway | 📋 planned | [#35](https://github.com/cryptuon/streamsync/issues/35) |
| On-chain settlement batches | 📋 planned | [#8](https://github.com/cryptuon/streamsync/issues/8) |
| Reproducible end-to-end latency benchmark | 📋 planned | [#5](https://github.com/cryptuon/streamsync/issues/5) |
| Archive-node backfill from Old Faithful | 📋 planned | [#33](https://github.com/cryptuon/streamsync/issues/33) |

### Storage compression

`storage-core` prefixes each record with one byte (`0` for stored bytes, `1` for gzip).
Older unframed records require re-encoding. Gzip is the default. Selecting Zstd or Lz4
returns an error. Decoding uses the exact expected size when supplied and otherwise
limits output to 64 MiB, configurable with `CompressionEngine::with_max_decompressed_size`.

## Quick start

Prerequisites: Rust stable (edition 2021) and `cmake` (the `nng` crate builds NNG from source). The Solana 2.x client
crates make the debug `target/` directory large; CI sets `CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_PROFILE_TEST_DEBUG=0`
to keep it smaller. `Cargo.lock` is not committed yet, so dependencies resolve fresh. These commands mirror
[`.github/workflows/ci.yml`](.github/workflows/ci.yml); tests need no network or validator.

```bash
git clone https://github.com/cryptuon/streamsync.git
cd streamsync
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0

cargo check --workspace --all-targets   # type-check everything, including examples, tools, benches
cargo test --workspace                  # about 200 unit and integration tests
```

Run a node (see [QUICKSTART.md](QUICKSTART.md); the node indexes placeholder blocks until ingestion is real):

```bash
cargo build --release --bin streamsync
./target/release/streamsync init --output node.toml     # write a default node configuration
./target/release/streamsync start --config node.toml    # start a node (--role primary|secondary|observer)
./target/release/streamsync status                      # query a running node
./target/release/streamsync --help                      # all commands: start, gateway, init, status
```

All nodes must use the same `sharding.hash_function`. The default `xxhash` uses unseeded XXH3-64
on UTF-8 key bytes. Virtual nodes use `<node ID>:<zero-based decimal index>` as the key.
`sha256` uses the first eight digest bytes in big-endian order. When upgrading from `ahash`
or the old `xxhash` placeholder, update the configuration and rebuild the ring on every node.

### Tests

`cargo test --workspace` runs about 200 unit and integration tests across the workspace crates. The files under the
top-level `tests/` directory are not part of any crate and do not run yet.

| Library | Purpose | Unit tests |
|---------|---------|-------|
| `networking-core` | Gossip protocol, peer discovery | 45 |
| `sharding-core` | Hash ring, rebalancing, health | 60 |
| `consensus-core` | BFT-style consensus engine | 34 (+8 integration) |
| `distributed-duckdb` | Distributed query coordination | 8 |
| `idl-sync` | Behavioral IDL generation | 18 |
| `zk-reconstruction` | Compressed account recovery | 16 |
| `storage-core` | Compression, batch I/O | 8 |
| `solana-indexer` | RPC client, parsing | 6 |
| `program-parser` | SPL/Metaplex parsing | 0 |

## Project layout

```text
src/                 streamsync-node crate: binary `streamsync` plus library (node, query router, gateway, settlement, light client)
core-libraries/      workspace libraries: networking-core, sharding-core, consensus-core, distributed-duckdb,
                     solana-indexer, idl-sync, program-parser, storage-core, zk-reconstruction
programs/strm-token/ Anchor 0.30 draft program for staking and settlement (not in the workspace, never deployed)
examples/, tools/    demo and data-collection binaries (some call live Solana RPC endpoints)
tests/               not part of any crate; these files do not compile or run today
configs/             sample node configs (no longer parse, #13)
docs/                design docs and whitepaper source
documentation/       MkDocs site published at docs.cryptuon.com/streamsync
```

## Next steps

- [x] Core coordination libraries (gossip, sharding, consensus)
- [x] Racing competition system
- [x] Cluster health monitoring
- [ ] Real Solana ingestion in `solana-indexer`
- [ ] DuckDB-backed shard execution in `distributed-duckdb`
- [ ] Reproducible end-to-end latency benchmark (the sub-10ms target)
- [ ] `programs/strm-token`: fix review findings (including admin-only slashing), upgrade Anchor, build and test in CI
- [ ] Deploy to Solana devnet
- [ ] Recruit founding operators
- [ ] Launch testnet for validation
- [ ] Mainnet deployment (only by community consensus)

See [ROADMAP.md](ROADMAP.md) for the vision, milestones (devnet, founding operators, testnet, mainnet), the
**cheapest path to production**, and the production-viability checklist (incentive/settlement contract, latency-SLA
verification, shard rebalancing, failover, monitoring).

## Design

### Why this matters in 2026

The consumers of on-chain data have changed. It is no longer just dashboards and front-ends polling an RPC: it is
**autonomous agents making payments, on-chain and verifiable AI systems reading state to act on it, RWA platforms
reconciling ledgers, and real-time apps that render on every block**. These workloads share one requirement:
**reads that are fast, correct, and not gated by a single vendor.** An agent that settles a trade cannot afford
tail-latency spikes, mid-quarter rate limits, or a provider that quietly degrades. StreamSync's design aims at that gap:

- **Real-time data for agents and apps**: low-latency answers to account lookups, decoded state, transaction traces,
  and analytical SQL (design target: sub-10ms at the gateway; not measured).
- **Verifiable reads**: every answer is raced across independent operators and confirmed by verifiers; in the design,
  wrong results are slashed from operator bonds.
- **DePIN economics**: operators run on commodity hardware and compete for query revenue. No StreamSync-owned
  datacenter, no vendor lock-in.
- **Solana-native settlement**: coordination and payment settle on Solana in 5-minute batches (design; simulated today).

### Core principle: economic decentralization over geographic distribution

True decentralization isn't about where servers are located; it's about **who controls pricing, availability, and
access decisions**. Centralized indexing providers set pricing and service restrictions and are single points of
failure; as autonomous agents become primary consumers of on-chain data, that single-vendor dependency becomes a
systemic risk. StreamSync's answer is market-driven competition between independent node operators within a
performance-guaranteed protocol:

- **Multiple competing operators** from launch
- **Latency targets enforced through economic incentives** (design goal)
- **Market pricing**: supply and demand set prices
- **Protocol guarantees**: access cannot be censored or arbitrarily restricted
- **Competitive innovation**: operators compete on performance and features

### Technical architecture (design)

1. **Racing competition for query responses**: 3-5 nodes race to answer each query; the first correct response wins
   70% of the payment and verification nodes earn 15% each. Latency SLA (design): if the target, currently sub-10ms,
   is missed the customer doesn't pay. Not yet enforced in code.
2. **Specialized node operations**: ZK reconstruction specialists (high-compute nodes for compressed data gaps), cache
   optimizers (high-memory nodes for predictive caching), speed runners (low-latency nodes for account lookups), and
   archive nodes (high-storage nodes for historical data).
3. **Distributed DuckDB (planned)**: nodes specialize in data subsets, complex queries are split into parallel
   sub-queries, and DuckDB merges results. The `distributed-duckdb` crate currently has the query planner, sharding
   and racing coordinator, but does not link DuckDB yet; shard execution is simulated. Inter-node messaging uses NNG.
4. **Market-driven performance**: reputation scoring affects node selection and rewards; automatic slashing for poor
   performance or incorrect results (design).

### Network economics (design)

- **Payment options**: SOL or USDC per query
- **Racing rewards**: 70% winner, 15% each verifier
- **Batched settlement** every 5 minutes on Solana
- **Operator bonds**: collateral that can be slashed for wrong results, with a 7-day unbonding cooldown (design idea; no holder returns)
- **Customers pay only for performance delivered** (design): miss the latency target, no charge

### Implementation strategy (plan)

- **Phase 1, competitive launch**: 4-5 independent operators with 2-3 nodes each, shared technical standards,
  market-driven pricing.
- **Phase 2, network expansion**: open operator onboarding with staking requirements, geographic distribution,
  advanced specializations; governance by the community, through a DAO once it is formed.
- **Phase 3, ecosystem maturity**: permissionless participation, infrastructure diversity across cloud and bare metal,
  self-sustaining economics independent of founding entities.

## Reference

### Documentation

User documentation: [docs.cryptuon.com/streamsync](https://docs.cryptuon.com/streamsync/) (source in
[`documentation/`](documentation/)). To build it locally:

```bash
pip install mkdocs-material mkdocs-minify-plugin
mkdocs serve    # http://localhost:8000
mkdocs build
```

Developer documentation:

| Topic | Link |
|-------|------|
| **Why Economic Decentralization** | [docs/why-economic-decentralization.md](docs/why-economic-decentralization.md) |
| **Performance Guarantees** | [docs/performance-guarantees.md](docs/performance-guarantees.md) |
| **Token design (withdrawn)** | [docs/token-economics.md](docs/token-economics.md) |
| **Network Economics** | [docs/network-economics.md](docs/network-economics.md) |
| **Incentive Model** | [docs/incentive-model.md](docs/incentive-model.md) |
| **Architecture Overview** | [docs/architecture-overview.md](docs/architecture-overview.md) |
| **Core Libraries** | [docs/core-libraries.md](docs/core-libraries.md) |
| **Whitepaper** | [docs/whitepaper/](docs/whitepaper/) |
| **Getting Started** | [docs/getting-started.md](docs/getting-started.md) |
| **Roadmap & Cheapest Path to Production** | [ROADMAP.md](ROADMAP.md) |
| **Project Roadmap (detailed)** | [docs/project-roadmap.md](docs/project-roadmap.md) |

## Research

The design is described in the StreamSync whitepaper: LaTeX source in [`docs/whitepaper/`](docs/whitepaper/), and the
[whitepaper page](https://docs.cryptuon.com/streamsync/resources/whitepaper/) on the docs site. The earlier edition
contained the withdrawn token design; the published PDF holds a notice until it is rebuilt from the revised source.

## Contributing

StreamSync has a lot of self-contained work in well-tested Rust libraries, which makes it a good place to start.

- Start with an issue labelled [`good first issue`](https://github.com/cryptuon/streamsync/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
  or [`agent-ready`](https://github.com/cryptuon/streamsync/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready)
  (each names the files involved and has "Done when" criteria).
- The shortest path to something end to end is the paid query path epic ([#25](https://github.com/cryptuon/streamsync/issues/25)).
- See everything that is planned on the [roadmap board](https://github.com/orgs/cryptuon/projects/1).
- Ask questions or propose ideas in [Discussions](https://github.com/cryptuon/streamsync/discussions).
- Read [CONTRIBUTING.md](CONTRIBUTING.md) for the PR flow and [AGENTS.md](AGENTS.md) for commands, layout and
  conventions (for coding agents and humans alike).
- Looking for a longer-term role? See the [Cryptuon talent hub](https://github.com/cryptuon/talent).

Cryptuon Research is community-driven, with no company behind it; mainnet launches and tokens happen only by community
consensus (see the [charter](https://github.com/cryptuon/.github/blob/main/CHARTER.md)).

## Contributors

Thanks to everyone who has contributed. Pick an issue labelled [`good first issue`](https://github.com/cryptuon/streamsync/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
or browse the [roadmap board](https://github.com/orgs/cryptuon/projects/1) to join them.

[![Contributors](https://contrib.rocks/image?repo=cryptuon/streamsync)](https://github.com/cryptuon/streamsync/graphs/contributors)

See the [org-wide contributors wall](https://github.com/cryptuon/.github/blob/main/CONTRIBUTORS.md).

## License

MIT, see [LICENSE](LICENSE).

---

## Part of Cryptuon Research

`streamsync` is one of [20 open-source blockchain-infrastructure projects](https://www.cryptuon.com/projects) from **[Cryptuon Research](https://www.cryptuon.com)**: blockchain theory, shipped as protocols.

**Related projects:** [SolanaVault](https://solanavault.cryptuon.com/) · [Switchboard](https://switchboard.cryptuon.com/) · [SolanaLM](https://solanalm.cryptuon.com/)

Docs: [docs.cryptuon.com/streamsync](https://docs.cryptuon.com/streamsync/) · Contact: [contact@cryptuon.com](mailto:contact@cryptuon.com)
