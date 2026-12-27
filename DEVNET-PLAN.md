# Devnet plan

Goal: smallest real on-chain proof for Colosseum / grant.

## MVP program
- create_launch: creator, name, symbol, metadata URI
- bonding curve buy/sell with SOL (devnet)
- dev buy cap 5%, vesting schedule stored on-chain
- anti-whale cap per wallet
- mint authority burned / freeze authority revoked at creation (verify in tests)
- liquidity lock account, no withdraw instruction for creator

## Tests (rug attempts must fail)
1. Creator tries pull liquidity -> fail
2. Creator tries mint more -> fail
3. Creator tries freeze holder -> fail
4. Dev buys over cap -> fail
5. Whale wallet over cap -> fail
6. Normal buy/sell -> pass

## Demo
- Public devnet demo page connected to program
- Video: launch, buy, try rug moves, all blocked

## Not in MVP
- Mainnet, real money, audit, token sale promises
