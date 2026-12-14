# StreamSync Token Economics (withdrawn)

> **Withdrawn, December 2026.** The earlier token design for StreamSync ($STRM) has been withdrawn. It included allocations and sales that the Cryptuon Research community rules out.

Whether StreamSync ever has a token is for the community to decide by consensus, once it is ready for mainnet. Any token would be earned through contribution or protocol work and never sold, with no team, advisor or investor allocation, and the maintainer bound by the same rules as every contributor.

Cryptuon Research is community-driven, with no company or legal entity behind it; a DAO will be formed as the community grows.

## What this means

- **There is no $STRM token.** It has not been minted, sold or listed anywhere.
- The earlier supply figure, allocation table, emission schedule, fee discounts for holders, staker revenue share and operator return targets are withdrawn.
- `programs/strm-token` is a draft Anchor program: not in the Cargo workspace, not built in CI, never deployed and unaudited. Its `slash` instruction is admin-only, and reward records come from a single oracle key; both are open review findings.
- Operator bonds (collateral that can be slashed for wrong results) remain a design idea for securing the network, with no holder returns. See [network-economics.md](network-economics.md) and [incentive-model.md](incentive-model.md).
