# Host sampling fixture alignment

Removed the retired attached-image count and hdiutil input from the language-neutral sampling corpus and the corresponding TypeScript tests. The macOS injected-port assertion now requires no hdiutil call; platform memory, pressure, cgroup, file table, process tree, live macOS kernel comparison and independent SQLite pressure checks remain. No production sampler was edited in this task.

Focused suite: `repo tools exec --light bun -- test './🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📡️sampling/🟦️.ts'` passed 14 tests and 94 assertions in run `20261216T224241560Z-93629-k2mo1x`. A subsequent change corrected only a test title.
