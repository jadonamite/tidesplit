# TIDESPLIT: Streaming Revenue & Time-Locked Vesting on Stellar

TIDESPLIT is a decentralized protocol built on Soroban that enables continuous, real-time value distribution. Unlike traditional batch payments, TIDESPLIT allows revenue to flow second-by-second to stakeholders based on dynamic split configurations and vesting curves.

## Key Features
- **Continuous Streaming:** Real-time accrual calculated on-chain via ledger timestamps.
- **Oracle-Free Vesting:** Linear, Cliff, and Milestone curves driven by Soroban primitives.
- **Atomic Path Payments:** Claim in any Stellar asset via the built-in DEX.
- **Dynamic Reconfiguration:** Update split percentages for future revenue without affecting accrued balances.

## Architecture
TIDESPLIT uses a modular contract design:
- `StreamFactory`: Deployment and validation.
- `StreamVault`: Secure escrow of funds.
- `VestingEngine`: Pure math for claimable amounts.
- `ClaimRouter`: Multi-stream claims and asset conversion.

## Getting Started
Refer to [docs/deployment-guide.md](./docs/deployment-guide.md) for local development setup.
