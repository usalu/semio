# Isolated APFS Recovery Integration

The existing macOS integration test in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🧪️tests/🟦️.ts:108–132` ran under the ticket generated directory. Before execution, `repo capacity status` reported 16 attached images against the authored maximum of 32 and 32.44 GiB host free against the 13.5 GiB hard mark. The test owns its isolated 1.25 GiB home image and 1→2 GiB sparse shard, and cleans both. It supplies simulated host measurements to its growth plan; this is not evidence that the production lane budget admits growth.

```sh
SEMIO_TEST_ARTIFACT_DIR="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🗑️generated" SEMIO_LANGUAGE=en repo tools exec --light bun -- test --config /dev/null --test-name-pattern 'on macOS a mounted image cannot be stretched' './🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🧪️tests/🟦️.ts'
```

Result: 1 pass, 19 assertions, 22.12 seconds. The actual managed shard lifecycle refused growth while a holder had a file open, then detached, grew from 1 to 2 GiB, remounted, preserved both test files, and published matching receipt and ledger capacity. Afterward no `real-*` scratch directory remained under the ticket generated directory; `repo tools exec --light hdiutil -- info -plist` had no matching test mount reference.

This test validates the real planned shard growth lifecycle with its own image. It checks backing pathname and preserved content but does not compare the backing inode before and after, and it does not exercise the new pooled-lane recovery method, its external collector claim, or the real production budget. Those are distinct verification limits. No existing launch, compiler store or unrelated mount was modified.

The test was then extended to compare the exact backing file device and inode before and after the planned grow, and to compare mounted `statfs` capacity across remount. The same targeted command passed again: 1 test, 21 assertions, 13.84 seconds. Both identity and increased mounted capacity were observed. The focused diff contains only the `statfsSync` import and these assertions. No matching test mounts or `real-*` generated scratch directories remained. This still does not exercise the pooled-lane recovery method or production-budget admission.
