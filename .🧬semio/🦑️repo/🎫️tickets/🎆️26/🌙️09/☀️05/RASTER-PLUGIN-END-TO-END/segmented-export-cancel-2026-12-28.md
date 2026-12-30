# Segmented export cancellation

The declared media export path could stay pending after Cancel while awaiting the destination, its first write, or the pre-delivery callback. The checked export already compared the captured document owner and revision before publishing. Cancellation now also releases the caller's wait at the pre-commit identity checks and destination phases.

A late destination is aborted as soon as it arrives. An acquired destination is retired once, without waiting for abort acknowledgement. The producer receives its exact handle cancellation when pages remain. Neither a late write nor a late preparation callback can publish a download or send subsequent progress. Once the final close starts, the host waits for that commit and reports its actual result. An unfinished producer RPC itself is a separate cancellation boundary.

All three neutral interruption cases reproduced the pending result before the implementation, with the other 30 tests passing in run `20261228T152206341Z-67247-gy6ig4`. Ajv validates the vectors. XState checks sink retirement after cancellation and the port fixture checks the actual producer handle, zero close calls, bounded page reads and exact write count. The full checked export suite passed 33/33 in live `20261228T152315593Z-68563-rzthsw` and the private successor frontend `20261228T152343829Z-69129-gf0hap`. The latter now also checks cancellation before the next page and refuses an empty nonterminal page immediately, matching the live receiver. These are source tests using controlled ports and deliberately stalled promises.

The staged Pages directory still holds the earlier verified build. The checked export cancellation and held-gradient keyboard fix both passed in the private successor source. The frozen gradient witness passed 3/3 in `20261228T152343829Z-69130-tg28nr`. No browser was started for these changes. At 15:24 UTC the two receipt source paths were still absent and the local Warden reported negative headroom against its protected floor.

## Files

- Renderer `🎬️media/📤️file/🟦️.ts`
- Checked media export tests, declaration fixture and declaration schema in renderer `🧪️tests/📤️checked-media-export`
- Private successor alignment in renderer `🎬️media/🚚️lifecycle/🟦️.ts`
