# Snapshot lane duplicate export

The snapshot lane-bound module declared `isSnapshotLaneRootV1` twice, making the module invalid JavaScript and blocking the time-travel boot and inventory suites at import. Removed the second declaration and retained the implementation that checks the admitted receipt and compares normalized paths using `relative`.

`node --check` passes. The requested dev owner Vitest `time-travel/` run passed 3 files and 52 tests, including the two previously blocked suites. The capacity-admitted native lane-bound Bun suite passed 10 tests and 22 assertions in run `20261220T073933899Z-2-2dqtms`. An initial Bun invocation without `./` was interpreted as a filter and found no tests; the corrected run passed. The pre-fix import failure remains in `🗑️generated/dec20-time-travel-invalidation-green.log`.

The exact dev command from the repository root was:

```sh
node node_modules/vitest/vitest.mjs run -c '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🎚️config/🟦️.ts' --maxWorkers=1 'time-travel/'
```

A separate real-module probe using a temporary root-mode receipt checked five cases: normalized `./` and `child/..` paths are recognized as the root, while a child path, foreign workspace and missing receipt are refused. All five passed; the temporary receipt was removed.
