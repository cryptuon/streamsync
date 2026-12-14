# Operator Rewards

How node operators would be paid for verified query work.

!!! note "Design idea, not live"
    Nothing on this page is deployed. The earlier $STRM token design, including its emission schedule, staker revenue share and earnings projections, has been withdrawn (see [the notice](strm-token.md)). Operators are paid out of the query fees users pay for the work they do; there are no token-holder returns.

---

## Reward Sources

### 1. Query Racing (Primary)

The fee for a query is split between the node that answers first and the verifiers that confirm the answer:

| Role | Share | Description |
|------|-------|-------------|
| **Winner** | 70% | First correct response |
| **Verifier 1** | 15% | Confirms correctness |
| **Verifier 2** | 15% | Confirms correctness |

These are the draft constants in the `programs/strm-token` Anchor program (`WINNER_REWARD_BPS`, `VERIFIER_REWARD_BPS`). The protocol fee is 0% in the draft.

### 2. Specialization and Performance Bonuses (proposed)

Earlier design notes proposed bonuses for specialised capabilities (archive, cache, reconstruction) and for very low latency. These are open for community review and are not implemented on-chain.

---

## Reward Calculation

### Example Query

```
Query fee: 100 units (paid in SOL or USDC)

Winner:      100 × 70% = 70 units
Verifier 1:  100 × 15% = 15 units
Verifier 2:  100 × 15% = 15 units
```

A wrong answer earns nothing and, once slashing exists, puts the operator's bond at risk (see [Operator Staking](staking.md)).

---

## Settlement

### Batch Settlement

In the design, rewards are batched every 5 minutes to keep transaction costs down:

```mermaid
timeline
    title Reward Settlement
    12:00 : Queries 1-100 executed
    12:05 : Batch 1 settled on-chain
    12:05 : Queries 101-200 executed
    12:10 : Batch 2 settled on-chain
```

In the draft program, reward records are submitted by a single oracle authority key, which is another open review finding.

---

## Maximizing Rewards

### 1. Optimize Performance

```rust
// Faster = more wins
priority_order = [
    "Minimize latency",     // #1 factor for winning
    "Maximize accuracy",    // Required for payment
    "Maintain uptime",      // Stay in selection pool
];
```

### 2. Choose the Right Specialization

| Hardware Strength | Best Specialization |
|-------------------|---------------------|
| High RAM (128GB+) | Cache Optimizer |
| Low-latency network | Speed Runner |
| Large storage (4TB+) | Archive Node |
| High CPU (32+ cores) | Reconstruction Spec |

### 3. Geographic Positioning

Position near major user clusters:

- US East (NYC, Virginia)
- US West (California)
- Europe (Frankfurt, London)
- Asia (Singapore, Tokyo)

---

## FAQ

??? question "Can I earn rewards today?"
    No. Nothing is deployed.

??? question "Are there earnings projections?"
    No. Earlier projections were withdrawn. Earnings would depend entirely on real query demand.

??? question "What if I miss a race?"
    No reward for that query, but no penalty.
