# deribit-btc

Deribit BTC non-option market-data feed.

Covers active BTC USD inverse futures, BTC-base USDC linear futures, and BTC-base spots (`BTC_USDC`, `BTC_USDT`, `BTC_USDE`). Options and combos are out of scope.

## Crates

| Crate | Role |
|-------|------|
| `deribit-types` | Shared identity, registry, FeedEvent, fixed decimals |
| `deribit-feed` | Runtime, metadata, normalize, TCP MessagePack fan-out (`:6003`) |
| `deribit-feed-ws` | Public WebSocket session (reconnect / desired-set) |
| `deribit-journal` | Append-only journal queue |
| `deribit-clickhouse` | ClickHouse batch persistence (`deribit_btc`) |

## Docs

- Plan: [`DERIBIT_BTC_FEED_PLAN.md`](DERIBIT_BTC_FEED_PLAN.md)
- Status: [`docs/STATUS.md`](docs/STATUS.md)
- Runtime: [`docs/FEED_RUNTIME.md`](docs/FEED_RUNTIME.md)
- Deploy: [`deploy/`](deploy/)
