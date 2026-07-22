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
| `deribit-clickhouse` | ClickHouse batch persistence |

## Runtime

See [`docs/FEED_RUNTIME.md`](docs/FEED_RUNTIME.md) and [`deploy/`](deploy/).
See [`docs/STATUS.md`](docs/STATUS.md) for implementation status.

Venue modules copied from hip-3 are stubs pending Deribit rewrite on subsequent feature branches.
