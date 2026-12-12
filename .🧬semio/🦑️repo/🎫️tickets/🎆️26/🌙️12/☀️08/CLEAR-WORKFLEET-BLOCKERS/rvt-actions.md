# RVT actions (12/12, restore of the g1-m14 04:26:47-49 stale puts)

Method: every non-git put/delete of g1-m14 between 04:20 and 04:30 (1731 events, 1731 paths) compared with the previous head by hlc over all origins (own earlier events included; `stl-tools/rvt-compare-heads.py`). 1717 equal the previous head (echoes of heads). 14 differ: each is a put over a head that is a DELETE (by g1-server or g1-m05) with no later event: stale resurrections. `🎓️.../🏗️structure/🟦️.ts` (guard counted 15th) is NOT stale: m14's put bb1ba675 equals the earlier head (m03 07:37, re-put by m14 07:48:32) and the git HEAD blob; kept.

Rule per path: re-hash and re-stat immediately before writing; skip if mtime > event time + 3 s or sha differs from m14's put; remove the file, rmdir empty parents (`stl-tools/rvt-restore.py`).

| time | action | path |
|---|---|---|
| 04:53:53 | deleted; removed empty dirs 1 | `🌎️hub/🧩️compositions/🏗️fem/🧪️tests/🔬️page-ingress/🧫️fixtures/browser-2d-host-view.json` |
| 04:53:53 | deleted | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/minimum-wait.test.ts` |
| 04:53:53 | deleted | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/🧫️fixtures/minimum-wait.json` |
| 04:53:53 | deleted | `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encoding/🫳️borrowed/record.rs` |
| 04:53:53 | deleted | `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encoding/🫳️borrowed/text-source.rs` |
| 04:53:53 | deleted | `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encoding/🫳️borrowed/token.rs` |
| 04:53:53 | deleted | `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encoding/🫳️borrowed/tree.rs` |
| 04:53:53 | deleted | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/📖️reads.json` |
| 04:53:53 | deleted | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/📖️schema.json` |
| 04:53:53 | deleted | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/🔣️.json` |
| 04:53:53 | deleted | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/🧬️schema.json` |
| 04:53:53 | deleted | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🌫️unmeasured-booking/🔣️.json` |
| 04:53:53 | deleted; removed empty dirs 1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🌫️unmeasured-booking/🟦️.ts` |
| 04:53:53 | deleted; removed empty dirs 1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/📐️unmeasured-booking/🟦️.ts` |
