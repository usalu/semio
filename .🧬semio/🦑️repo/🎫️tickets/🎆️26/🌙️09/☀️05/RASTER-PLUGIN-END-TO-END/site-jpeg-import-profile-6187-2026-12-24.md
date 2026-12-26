# JPEG import on 6187 (new plugin, old page): poll timings and the crash (2026-12-24, about 22:00)

Copy of 6187 (`/private/tmp/p6/site-v2r`) on 127.0.0.1:6180; only its shard worker was changed to time polls. JPEGs generated in the page (gradient plus noise, quality 0.9). The machine was not quiet.

## Crash
`plugin.guest-panic: index out of bounds: the len is 9 but the index is 9`, `🏪️store/🔗️backbone/📤️atomic-actor-send.rs:55:9`. The 1000×1000 JPEG (411 kB file) ended in this after about 110 s: "This plugin stopped". `advance_actor_body` keeps a 9-byte prefix, room for a 3-byte length; a body of 2 MiB or more needs a fourth byte, while the message limit is 64 MiB. Readers stop at 3 bytes too (`📥️atomic-inbox.rs` `parse_atomic_hot`, `🧩️atomic-transport.rs` `atomic_wire_front`). Patch: `actor-wire-length-prefix-on-l2n.patch` (all three, dry-run clean, **not compiled, no test**). Whether something further on also limits the size is not checked.

## Poll timings
Polls do **not** get longer. There are two phases:

| | first phase (0–18 s) | second phase (18 s until the end) |
| --- | --- | --- |
| turns | many short ones | one every 0.78 s |
| polls per turn | few | about 79, each about 9.8 ms (longest seen 25 ms) |
| drive steps per turn | 512 | 512, stop reason `carried` |

Every turn of the second phase spends exactly the same: 4,100 copied items, 255,868 copied bytes, 114,688 bytes reserved and released, 28,481 work units, one `send-message` asking for a partial UI refresh, about 2 host calls per poll (0.3 % of the time). The figures are the same for 1000×1000 and 3000×2000, so this phase works in fixed-size steps and only their number grows with the image. The units counter in the panel rose about 38 per second, roughly 30 per turn.

3000×2000: still in the second phase after 244 s, when I stopped it.

## Archive import after wiping storage, same build
| archive | result |
| --- | --- |
| one empty layer (868 B) | imports, layer shown, no trap |
| 500×500 photo (1,001,457 B) | imports, shown; Export PNG equals the fed image in all 250,000 pixels |
| demo | **not possible**: Actions › Set Active Example stops the plugin (`original-turn.native-return-refused: InvariantViolated: typed producer changed its original action storage or factory`), also on a fresh document |
| three strokes and an erase | **not possible**: strokes do nothing on this build (selected empty layer, real mouse drag: no paint, no history entry, no console message) |

A 500×500 PNG import on a fresh document works (an earlier crash seen after one came from Set Active Example, clicked just before). Export PNG now opens a form (width, height, scale shown as 1) and needs Execute; the result has the document's size.
