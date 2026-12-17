# Diamond Source Closure Census

The repository native source-closure analyzer was run with the actual wasm target configuration, once over the current tree and once through the ticket-only Diamond overlay. It counts included schema assets as bytes and active Rust lines as the native admission tool does. No source was mounted and no compiler was run.

| Closure | Live bytes | Diamond bytes | Delta | Live active lines | Diamond active lines |
| --- | ---: | ---: | ---: | ---: | ---: |
| Inference | 246,336 | 253,162 | +6,826 | 3,500 | 3,546 |
| Model | 240,742 | 249,658 | +8,916 | 2,311 | 2,320 |
| Records | 238,837 | 248,696 | +9,859 | 705 | 710 |
| Snapshot sources | 198,361 | 208,986 | +10,625 | 8 | 8 |
| Snapshot converters | 75,161 | 78,450 | +3,289 | 589 | 591 |
| Machine planning | 149,975 | 154,108 | +4,133 | 2,417 | 2,450 |

All measured candidates remain under 262,144 bytes; inference is closest, with 8,982 bytes remaining. The inference root aggregator itself changes from 70,175 to 71,472 bytes and from 832 to 836 active lines; the other named closure root files are unchanged except machine planning, which changes from 1,871 to 1,938 bytes and from 56 to 58 active lines. The complete model root aggregation is 249,658 bytes as shown in the table. The metrics include the candidate schema/asset projections, not just changed Rust files.

The separate dormant fifteen-adapter carve still passes fresh anchored stage and pinned rustfmt. Its independent overlay moves inference from 246,336 to 227,743 bytes and 3,500 to 3,283 active lines, while machine planning rises from 149,975 to 169,704 bytes and 2,417 to 2,655 active lines. Model, records and snapshot source closures remain unchanged. The carve is not required for this Diamond candidate; it is uncompiled and must be rebased before any later mount.

Rerun `measure-diamond-closure.mjs` or `measure-recipe-carve-closure.mjs` after further changes. These source measurements do not establish native compile success or runtime behavior.
