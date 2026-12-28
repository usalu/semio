# CAD result outline segment budget

The CAD edit now shares its existing 4,096-segment viewport budget among drawable replacement objects. It takes the first segment of each object before second segments compete, then returns selected endpoints in their original object/segment order. A result below or exactly at the budget retains all previously emitted endpoints in the same order. For the dense-first fixture, the old prefix exposed [4096, 0, 0] segments and the shared budget exposes [2047, 3, 2046].

The selector holds at most 4,096 placed segments during collection. Segment endpoint placement is lazy, so a dense tail is never converted into a second unbounded world-point vector. The existing per-object tessellator remains the source of exact outline chords and deduplication. It still builds one object's full mesh buffer at a time. Disconnected lumps held inside a single returned object share that object's allocation, and more than 4,096 drawable objects cannot all receive a segment. Preview qualification through the full crate and browser is pending.

Files under the CAD editor interaction's `🧮️edits` directory and their verified SHA-256 digests:

| File | SHA-256 |
| --- | --- |
| `🦀️.rs` | `e24367adeb65ae2728e5d0dbc8c169c07a50bcd2d62fe5aef5d9694d9b687d05` |
| `🧪️tests/🦀️.rs` | `1cfab4973ffb6b659e6ed2dae5df5ef7b5c1cf4c47b4cf4c2d88ac5f9912d714` |
| `🧪️tests/segments.json` | `0ee51d2ce32ca71768d879b07fba562abfd951dd809aecac54e92b0bde17bfec` |
| `🧪️tests/oracle.py` | `aee341b50230726ff8a9f347f134aca983534adafa640c6bd397ab48470c1329` |

- The old prefix failed the dominant-first fixture in run `20261228T052739268Z-17262-aejue9`.
- SQLite independently selected outlines and checked exact endpoints, order and length against all eight neutral fixture rows (run `20261228T052949111Z-23509-xq1d3r`).
- The registered host nightly compiled and tested the exact source of the new selector with standard library dependencies only. The eight neutral cases and a lazy-tail test with three million possible segments passed (run `20261228T052922161Z-22445-aekhzq`). The whole CAD interaction crate was not compiled for this work while the release builds were active.
