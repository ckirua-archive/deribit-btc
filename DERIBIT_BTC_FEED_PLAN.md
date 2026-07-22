# Deribit BTC feed plan

Private feed for Deribit’s **active BTC non-option** instruments, scaffolded from the hip-3 architecture (read-only copy; no hip-3 build dependency).

## Goals

- Discover and subscribe to BTC USD inverse futures, BTC-base USDC linear futures, and BTC-base spots.
- Normalize book / trades / ticker into `FeedEvent`.
- Fan out length-prefixed MessagePack on TCP **`:6003`** (distinct from hip-3 `:6002`).
- Persist via append-only journal + ClickHouse database `deribit_btc`.

## Non-goals (v1)

- Options / combos
- Authenticated Deribit (orders, account)
- Sharing ports or ClickHouse DB names with hip-3

## Architecture

```text
Deribit REST get_instruments → metadata discovery → SymbolRegistry
Deribit public WS → session (reconnect / desired-set) → normalize → FeedCore
FeedCore → MessagePack TCP | journal | ClickHouse | health metrics
```

## Crates

| Crate | Role |
|-------|------|
| `deribit-types` | Identity, registry, universe filter, FeedEvent |
| `deribit-feed` | Runtime, discovery, normalize, TCP server |
| `deribit-feed-ws` | Public WS decode + subscription session |
| `deribit-journal` | Append-only MessagePack journal |
| `deribit-clickhouse` | JSONEachRow persistence + projections |

## Branch / merge order

1. `feat/scaffold`
2. `feat/types-registry`
3. `feat/ws-metadata`
4. `feat/normalize-tcp`
5. `feat/persist`
6. `feat/deploy-docs`

Each branch merges to `main` only after `cargo test --workspace` passes.

## Deploy

- Unit: [`deploy/deribit-feed.service`](deploy/deribit-feed.service)
- Env template: [`deploy/deribit-feed.env.example`](deploy/deribit-feed.env.example)
- Runtime notes: [`docs/FEED_RUNTIME.md`](docs/FEED_RUNTIME.md)
- Status: [`docs/STATUS.md`](docs/STATUS.md)
