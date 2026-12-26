# Acceptance on 6195 (6194 with the stock renewed below 87% instead of 25%), 2026-12-25 about 05:25 to 06:25

Built-in browser, background pane. "4 MP photo" = 4000×3000 JPEG, 6.4 MB, noisy pattern, scaled to 2364×1773. Each row in a freshly loaded page with wiped storage unless it says otherwise.

## Loses work
| case | result |
| --- | --- |
| 4 MP import → **Flatten Image** (2 of 2) | `flattenLayers refused: completion-unconfirmed`; the next PNG export traps (wasm `unreachable`); **the document never opens again**, every reload ends in "This plugin stopped" (first run: `original-turn.native-return-refused: authority (invalid-value)`, Export Document from there is 573 bytes) |

## Kills the plugin
| case | result |
| --- | --- |
| 4 MP import → Add Layer → Merge Down | `mergeDown refused: completion-unconfirmed`, Inspection goes empty, `raster (raster#1): shard 0 worker fault [handler/turn]: wasm trap: wasm unreachable instruction executed`; no panic text; whether the document reopens was not checked here |

## Cancel of a 4 MP import
| when | result |
| --- | --- |
| as soon as Cancel appears (13 s) | cancels in 8 s; **the next import does nothing** |
| midway (15 s) | cancels in 2 s (next import not tried) |
| late (21 s) | `cancelTypedOperation refused: operation cancellation authority does not match`; the import completes |

## Works on the 4 MP photo
Import (23 s), PNG export (8 to 12 s), Add Layer, Resize Pixels (to 512×512), horizontal scale 2.

## Not done here
Filters (measured on 6194, too slow, with colour), two 4 MP photos plus reload (the coordinator saw the second refused by the size budget), part B (the coordinator measured JPEG and PNG), C to E.
