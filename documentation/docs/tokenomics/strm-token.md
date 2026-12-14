# $STRM token design (withdrawn)

!!! warning "Withdrawn, December 2026"
    The earlier token design for StreamSync ($STRM) has been withdrawn. It included allocations and sales that the Cryptuon Research community rules out.

Whether StreamSync ever has a token is for the community to decide by consensus, once it is ready for mainnet. Any token would be earned through contribution or protocol work and never sold, with no team, advisor or investor allocation, and the maintainer bound by the same rules as every contributor.

Cryptuon Research is community-driven, with no company or legal entity behind it; a DAO will be formed as the community grows.

---

## What this means today

- **There is no $STRM token.** It has not been minted, sold or listed anywhere. Any claim that $STRM can be bought on an exchange is false.
- The earlier supply figure, allocation table (including team, early-investor and liquidity allocations), emission schedule, fee discounts for holders and staker revenue share are all withdrawn.
- The `programs/strm-token` Anchor program in the repository is a draft. It is not in the Cargo workspace, not built in CI, never deployed and unaudited. Its slashing instruction is admin-only today, so it does not yet provide permissionless, evidence-based slashing.
- Operator bonds (stake that can be slashed for wrong results) remain a design idea for securing the network. See [Operator staking](staking.md). They are collateral, not an investment, and carry no token-holder return.
