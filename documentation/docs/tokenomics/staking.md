# Operator Staking

Operator bonds: a design idea for making wrong answers costly.

!!! note "Design idea, not live"
    Nothing on this page is deployed. The earlier $STRM token design has been withdrawn (see [the notice](strm-token.md)), so there is no token to stake today. Whether StreamSync ever has a token, and what an operator bond would be denominated in, is for the community to decide by consensus once the network is ready for mainnet.

---

## Overview

In the proposed design, an operator posts a bond before its node can serve queries. The bond serves as:

- **Collateral** against wrong results and misbehaviour
- **Economic commitment** to the network
- **Selection weight** for query routing

A bond is collateral that can be slashed. It is not an investment and carries no return for holding it. Operators are paid only for verified work (winning or verifying query races), as described in [Operator Rewards](rewards.md).

---

## Proposed Parameters

These are draft values from the `programs/strm-token` Anchor program and earlier design notes. They are open for community review.

| Parameter | Draft value |
|-----------|-------------|
| **Minimum bond** | Set in program config (draft constant: 1,000 units) |
| **Unbonding cooldown** | 7 days |
| **Maximum slash** | 50% of bond per action (program constant) |

---

## Bond Lifecycle (draft program)

The draft Anchor program implements these instructions:

| Instruction | Description |
|-------------|-------------|
| `stake` | Post a bond to register a node |
| `begin_unstake` | Start the 7-day unbonding cooldown |
| `withdraw` | Return the bond after the cooldown |
| `claim_rewards` | Claim settled payment for verified work |
| `slash` | Penalise a misbehaving node |

The program is not in the Cargo workspace, not built in CI, never deployed and unaudited.

---

## Slashing

### Current state

In the draft program, `slash` is an **admin-only** instruction: a single admin key decides when and how much to slash. That is not acceptable for a live network, and it is listed as an open review finding. Permissionless, evidence-based slashing has to be designed, implemented and audited before any mainnet launch.

### Intended conditions

| Violation | Evidence |
|-----------|----------|
| Wrong query result | Conflicting result confirmed by verifiers |
| Extended downtime | Missed heartbeats |
| Consensus violation | Protocol logs |
| Malicious behaviour | Evidence from multiple verifiers |

Penalty sizes are not final and are left to community review.

### Reducing slashing risk

1. **Maintain uptime** - use redundant infrastructure
2. **Monitor performance** - set up alerts
3. **Stay updated** - run the latest software version
4. **Test updates** - use a local or devnet setup first

---

## FAQ

??? question "Can I stake today?"
    No. Nothing is deployed and there is no token.

??? question "Does a bond earn a yield?"
    No. A bond is collateral. Operators are paid only for verified query work.

??? question "Who decides the bond size and slashing rules?"
    The community, by consensus, before any mainnet launch.
