# Architecture (draft)

Paper prototype only. No mainnet contracts yet.

## Goal
Launch rules enforced in contracts, not promises.

## Core accounts
- Launch: creator, name, symbol, metadata URI, created_at
- Curve: SOL reserve, token reserve, price state
- Vesting: dev allocation, unlock schedule
- Holder cap: max per wallet

## Instructions (MVP)
- create_launch
- buy
- sell
- claim_vested (only after unlock)

## Blocked by design
- No creator withdraw-liquidity instruction
- Mint authority burned at creation
- Freeze authority revoked at creation
- Dev buy over cap fails
- Wallet over anti-whale cap fails

## Tests first
Write rug-attempt tests before mainnet. All must fail.
Normal buy/sell must pass.
