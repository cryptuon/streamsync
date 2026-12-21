# StreamSync — Decentralized Data Infrastructure for the Agent Economy

[![CI](https://github.com/cryptuon/streamsync/actions/workflows/ci.yml/badge.svg)](https://github.com/cryptuon/streamsync/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/cryptuon/streamsync)](LICENSE)

**[🌐 Site](https://streamsync.cryptuon.com/) · [📚 Docs](https://docs.cryptuon.com/streamsync/) · [🗺️ Roadmap](ROADMAP.md) · [🔬 Cryptuon Research](https://github.com/cryptuon)**

> **Active development.** StreamSync is under active development. APIs,
> schemas, and on-chain layouts may change between releases.
> Production use at your own risk. Issues and PRs welcome.

StreamSync is a Rust prototype of a **decentralized indexing network for Solana**: staked,
independent operators race to answer each query, verifiers cross-check the answer, and
rewards settle on Solana. The design target is low single-digit-millisecond reads with a
latency SLA enforced by stake. That target is **not yet measured**: there is no end-to-end
benchmark in this repo, and several layers are still simulated (see [Project Status](#project-status)).
MIT-licensed.

- Documentation: <https://docs.cryptuon.com/streamsync/>
- Marketing site: <https://streamsync.cryptuon.com/>
- Roadmap & cheapest path to production: [ROADMAP.md](ROADMAP.md)

## Why this matters in 2026

The consumers of on-chain data have changed. It is no longer just dashboards and
front-ends polling an RPC — it is **autonomous agents making payments, on-chain and
verifiable AI systems reading state to act on it, RWA platforms reconciling ledgers, and
real-time apps that render on every block**. These workloads share one requirement:
**reads that are fast, correct, and not gated by a single vendor.**

An agent that settles a trade, or an AI that acts on decoded program state, cannot afford
tail-latency spikes, mid-quarter rate limits, or a provider that quietly degrades. It needs
a read layer with an *enforceable* latency SLA and correctness that is backed by capital,
not a marketing promise. That is exactly the gap StreamSync fills:

- **Real-time data for agents & apps** — low-latency answers to account lookups, decoded
  state, transaction traces, and analytical SQL (design target: sub-10ms at the gateway;
  benchmark in progress).
- **Verifiable reads** — every answer is raced across independent operators and confirmed by
  verifiers; in the design, wrong results are slashed from operator bonds. Correctness is collateralized.
- **DePIN economics** — operators run on commodity hardware and compete for query revenue.
  No StreamSync-owned datacenter, no single throat to choke, no vendor lock-in.
- **Solana-native settlement** — coordination and payment settle on Solana in 5-minute
  batches, making the network cheap to run and its incentives programmable.

StreamSync sits at the intersection of two 2026 infrastructure narratives — **DePIN** and
**real-time / verifiable data for the agent economy** — and treats them as one problem: the
fast, honest reads that everything else composes on top of.

## Core Principle: Economic Decentralization over Geographic Distribution

True decentralization isn't about where servers are located - it's about **who controls pricing, availability, and access decisions**.

**Current Problem**: Centralized indexing providers hold customers hostage with arbitrary pricing, service restrictions, and single points of failure. As autonomous agents become primary consumers of on-chain data, that single-vendor dependency becomes a systemic risk, not just an inconvenience.

**Our Solution**: Market-driven competition between independent node operators within a performance-guaranteed protocol.

### Why This Approach Wins

- **Day 1 Decentralization**: Multiple competing operators from launch
- **Performance First**: latency targets enforced through economic incentives (design goal)
- **Market Pricing**: Supply/demand sets prices, not corporate decisions
- **Protocol Guarantees**: Cannot be censored or arbitrarily restricted
- **Competitive Innovation**: Operators compete on performance and features
- **Agent-Ready**: Verifiable, low-latency reads that autonomous systems can settle on

## Technical Architecture

### 1. Racing Competition for Query Responses
- **3-5 nodes race** to answer each query
- **First correct response wins** 70% of payment
- **Verification nodes earn** 15% each for consensus
- **Latency SLA** (design): if the target, currently sub-10ms, is missed the customer doesn't pay. Not yet enforced in code

### 2. Specialized Node Operations
- **ZK Reconstruction Specialists**: High-compute nodes for compressed data gaps
- **Cache Optimizers**: High-memory nodes for predictive query caching
- **Speed Runners**: Low-latency nodes for simple account lookups
- **Archive Nodes**: High-storage nodes for historical data

### 3. Distributed DuckDB Architecture (planned)
- **Partial data per node**: Nodes specialize in data subsets
- **Parallel sub-queries**: Complex queries distributed across relevant nodes
- **Local result merging**: DuckDB to handle aggregation. The `distributed-duckdb` crate
  currently has the query planner, sharding and racing coordinator, but does not link DuckDB
  yet; shard execution is simulated
- **NNG communication**: inter-node messaging

### 4. Market-Driven Performance
- **Economic incentives** for speed and accuracy
- **Real-time pricing** based on supply and demand
- **Reputation scoring** affects node selection and rewards
- **Automatic slashing** for poor performance or incorrect results

## Network Economics

### Independent Operator Competition
- **Multiple independent entities** operate nodes from day 1
- **Compete for query revenue** through performance and specialization
- **Market-driven pricing** prevents vendor lock-in
- **Protocol-level guarantees** ensure access cannot be restricted

### Network Economics (design)
- **Payment options**: SOL or USDC per query
- **Racing rewards**: 70% winner, 15% each verifier
- **Batched settlement** every 5 minutes on Solana
- **Operator bonds**: collateral that can be slashed for wrong results, with a 7-day unbonding cooldown (design idea; no holder returns)

> **Token**: the earlier $STRM token design has been withdrawn. There is no StreamSync token; whether there ever is one is for the community to decide by consensus. See [docs/token-economics.md](docs/token-economics.md).

### Customer Value Proposition
- **Pay only for performance delivered** (design): miss the latency target, no charge
- **No vendor lock-in**: Multiple competing operators
- **Transparent pricing**: Market rates, not corporate decisions
- **Guaranteed availability**: Network-level redundancy
- **Protocol-level access rights**: Cannot be censored or restricted

## Implementation Strategy

### Phase 1: Competitive Launch (Months 1-6)
- **4-5 independent operators** with 2-3 nodes each
- **Full economic competition** from day 1
- **Shared technical standards** but independent operation
- **Market-driven pricing** and performance incentives

### Phase 2: Network Expansion (Months 6-18)
- **Open operator onboarding** with staking requirements
- **Geographic distribution** across regions and providers
- **Advanced specializations** and performance tiers
- **Governance** by the community, through a DAO once it is formed

### Phase 3: Ecosystem Maturity (Month 18+)
- **Permissionless participation** with automated admission
- **Full infrastructure diversity** across cloud and bare metal
- **Advanced features** driven by market demand
- **Self-sustaining economics** independent of founding entities

## Documentation

### User Documentation (MkDocs)

Build and serve the user-facing documentation:

```bash
# Install MkDocs with Material theme
pip install mkdocs-material mkdocs-minify-plugin

# Serve locally
mkdocs serve

# Build static site
mkdocs build
```

Visit http://localhost:8000 to browse the documentation.

### Developer Documentation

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

## Project Status

StreamSync is **pre-devnet**. The coordination libraries (gossip, sharding, consensus,
racing) are implemented and unit-tested; the data path and money path are not yet wired to
Solana. Honest status by component:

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
| Payment gateway (`src/gateway.rs`) | Partial | Solana and Stripe payment checks; in-memory state only |
| Settlement engine (`src/settlement.rs`) | **Simulated** | On-chain batch submission not implemented |
| Latency SLA (sub-10ms target) | **Not measured** | No end-to-end benchmark yet |

**Token:** none exists. The draft token code in this repo is not deployed and has no value. Whether StreamSync ever has a token is for the community to decide by consensus; any token would be earned, never sold.

### Tests

`cargo test --workspace` runs about 200 unit and integration tests across the workspace
crates. The files under the top-level `tests/` directory are not part of any crate and do
not run yet.

| Library | Purpose | Unit tests |
|---------|---------|-------|
| `networking-core` | Gossip protocol, peer discovery | 45 |
| `sharding-core` | Hash ring, rebalancing, health | 60 |
| `consensus-core` | BFT-style consensus engine | 34 (+8 integration) |
| `distributed-duckdb` | Distributed query coordination | 8 |
| `idl-sync` | Behavioral IDL generation | 18 |
| `zk-reconstruction` | Compressed account recovery | 16 |
| `storage-core` | Compression, batch I/O | 3 |
| `solana-indexer` | RPC client, parsing | 6 |
| `program-parser` | SPL/Metaplex parsing | 0 |

### Quick Start

```bash
# Clone and build
git clone https://github.com/cryptuon/streamsync.git
cd streamsync
cargo build --release

# Run tests (what CI runs)
cargo test --workspace

# Initialize a node
./target/release/streamsync init --config node.toml
./target/release/streamsync run
```

### Next Steps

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
- [ ] Mainnet deployment

See [ROADMAP.md](ROADMAP.md) for the vision, milestones (devnet → founding operators →
testnet → mainnet), the **cheapest path to production**, and the production-viability
checklist (incentive/settlement contract, latency-SLA verification, shard rebalancing,
failover, monitoring).

---

**The goal: a network that is economically decentralized from day 1, with technical decentralization following market-driven expansion.**

## Contributing

Open work is tracked in [issues](https://github.com/cryptuon/streamsync/issues) and on the
[Cryptuon roadmap board](https://github.com/orgs/cryptuon/projects/1). Start with
[CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md). Questions go to
[Discussions](https://github.com/cryptuon/streamsync/discussions).

## Contributors

Thanks to everyone who has contributed. Pick an issue labelled [`good first issue`](https://github.com/cryptuon/streamsync/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
or browse the [roadmap board](https://github.com/orgs/cryptuon/projects/1) to join them.

[![Contributors](https://contrib.rocks/image?repo=cryptuon/streamsync)](https://github.com/cryptuon/streamsync/graphs/contributors)

See the [org-wide contributors wall](https://github.com/cryptuon/.github/blob/main/CONTRIBUTORS.md).

---

## Part of Cryptuon Research

`streamsync` is one of [20 open-source blockchain-infrastructure projects](https://www.cryptuon.com/projects) from **[Cryptuon Research](https://www.cryptuon.com)** — blockchain theory, shipped as protocols.

**Related projects:** [SolanaVault](https://solanavault.cryptuon.com/) · [Switchboard](https://switchboard.cryptuon.com/) · [SolanaLM](https://solanalm.cryptuon.com/)

Docs: [docs.cryptuon.com/streamsync](https://docs.cryptuon.com/streamsync/) · Contact: [contact@cryptuon.com](mailto:contact@cryptuon.com)