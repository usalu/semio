# 🗃️ Do carried jobs use the shared cache? (31 December 2026, 14:35) Not decided

Found by play-on-the-fleet: after its carried wasm build on g1-m10 (14:24:47) neither of its two crates reached the shared cache. If this holds for all, 74 components would each compile some 540 common crates.

## Measured (published metric rings, `units-in-window.ts`)
| Machine, window | our carried jobs | uploads of content | hits of content |
|---|---|---|---|
| g1-m21, 04:30 to 05:26 | yes | 2,045 | 11,268 |
| g1-m21, 03:00 to 03:59 | yes | 1,357 | 12,892 |
| g1-m21, 06:00 to 07:59, per hour | no | 165 to 227 | 3,510 to 5,014 |
| g1-m17, 02:20 to 03:05 | yes (puzzle, energy) | 288 | 3,960 |
| g1-m17, 08:00 to 08:59 | no | 313 | 4,300 |
| g1-m10, 14:24 to 14:27 | yes (2 crates) | 2 (`.wasm`, log) | 7 |
| g1-m10, 13:38 to 13:41 | yes (2 crates) | 0 | 7 |

- Questions about units on g1-m10 during both jobs: 11 in three minutes, the machine's idle rate (about 230 an hour).
- `build.units.*` is 0 for every carried job, on g1-m21 too. Those counters may read only the machine's own cache root, so that proves nothing.

## Read
- g1-m21 keeps its Rust store in an image; g1-m10 and g1-m17 in a plain folder. There the native front prints "The case-sensitive compiler partition is unavailable on this host" and goes on (`🛟️native-fallback`).
- `🔗️unit-cache/🦀️.rs`, `variables`: when the unit cache answers "off", the native front compiles WITHOUT it and drops the reason (`SEMIO_UNIT_CACHE_REFUSAL` is read nowhere in the Rust front). So such a case would be silent.

## Tried
- The same function called on the hub with a plain folder as cache root: it answers with wrapper, endpoint, read-write. So a plain folder alone does not switch it off.

## Next
- play's second tiny run on g1-m10 prints the ten names of the environment from its build script (no token). Wrapper missing: the cause lies in the launch on that machine. Wrapper there: in the lookup or the upload.
- Whatever the cause: the native front must say when it compiles without the cache. For the native release list.
