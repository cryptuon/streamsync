# Roadmap

Development timeline and milestones.

---

## Current Status: Pre-devnet

The coordination libraries (gossip, sharding, consensus, racing) are implemented and unit-tested (about 200 tests). The data path and money path are not yet wired to Solana: ingestion is a stub, distributed shard execution and settlement are simulated, and the latency target has not been measured end to end. The earlier $STRM token design has been withdrawn ([notice](../tokenomics/strm-token.md)).

---

## Phase 1: Core Development

### Status

- [x] **Core Libraries** - networking, sharding, consensus
- [ ] **Solana ingestion** - `solana-indexer` is a stub
- [ ] **Distributed DuckDB** - planner and coordinator only; shard execution simulated
- [ ] **Settlement/bond program** - draft Anchor program; not built in CI, never deployed, admin-only slashing
- [ ] **Payment Gateway** - partial; SOL and USDC, in-memory state only
- [ ] **Settlement Engine** - simulated; on-chain batch submission not implemented
- [x] **Racing Competition** - Parallel query execution
- [x] **Node Specializations** - 4 node types
- [x] **Gossip Protocol** - Push/Pull/Heartbeat
- [x] **Cluster Management** - Rebalancing & health checks

---

## In Progress

### Phase 2: Network Launch

- [ ] **Devnet Deployment** - Deploy the reviewed settlement program to Solana devnet
- [ ] **Testnet Launch** - Public testnet
- [ ] **Security Audit** - Smart contract and protocol audit
- [ ] **Founding Operators** - Recruit 4-5 initial operators
- [ ] **Documentation** - Complete user and operator guides

---

## Planned

### Phase 3: Mainnet

- [ ] **Mainnet Deployment** - only once the community reaches consensus that the network is ready
- [ ] **Operator Onboarding** - Open registration
- [ ] **SDK Release** - TypeScript, Rust, Python SDKs

### Phase 4: Growth

- [ ] **Geographic Expansion** - Multi-region coverage
- [ ] **Advanced Features** - Webhooks, streaming
- [ ] **Governance** - DAO formed as the community grows

### Phase 5: Ecosystem (2026+)

- [ ] **Cross-chain Support** - Additional blockchains
- [ ] **Custom Indexers** - User-defined schemas
- [ ] **Enterprise Features** - Dedicated nodes, SLAs
- [ ] **Permissionless Operators** - Automated admission

---

## Milestones

```mermaid
gantt
    title StreamSync Roadmap
    dateFormat  YYYY-MM
    section Phase 1
    Core Development     :done, 2024-01, 2024-06
    section Phase 2
    Testnet             :active, 2024-07, 2024-12
    section Phase 3
    Mainnet             :2025-01, 2025-06
    section Phase 4
    Growth              :2025-07, 2025-12
```

---

## Get Involved

### For Developers

- Contribute on [GitHub](https://github.com/your-org/streamsync)
- Join technical discussions on [Discord](https://discord.gg/streamsync)

### For Operators

- Express interest in becoming a founding operator
- Join the operator waitlist

### For Users

- Try the testnet when available
- Provide feedback on the API
