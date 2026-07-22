# deribit-btc implementation status

**Status date:** 2026-07-22
**Branch:** `feat/scaffold` (landing on `main`)

## Current scope

Scaffold only:

- Workspace renamed from hip-3 (`deribit-types`, `deribit-feed`, `deribit-feed-ws`, `deribit-journal`, `deribit-clickhouse`).
- Default TCP listen port `6003`; Deribit mainnet/testnet URL defaults; `DERIBIT_*` env keys.
- Journal / TCP / health / ClickHouse infrastructure retained structurally.
- Venue-specific identity, metadata discovery, WS decode, and normalize remain Hyperliquid-shaped stubs and will be rewritten on `feat/types-registry` onward.

## Merge order

1. `feat/scaffold` (this)
2. `feat/types-registry`
3. `feat/ws-metadata`
4. `feat/normalize-tcp`
5. `feat/persist`
6. `feat/deploy-docs`
