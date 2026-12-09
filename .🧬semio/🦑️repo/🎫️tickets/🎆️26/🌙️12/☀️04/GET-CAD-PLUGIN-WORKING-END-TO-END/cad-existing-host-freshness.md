# CAD existing host freshness

A fresh playground attempted to build source cut `399cf6745bb3` and exited 137 during actual Rust prerequisite compilation under host memory pressure. The strict launch-only retry then exited 75. Its activation report classified the published CAD host as stale after 61 recorded source changes and the four required extension publications as stale after 30 changes each. All started with `Cargo.toml`. A separate exact host receipt check `20261209T120419216Z-94943-fpau4q` confirmed those 61 changes and zero host–guest contract source changes. The strict route still required current products. This evidence establishes source staleness and preserves the earlier compatibility qualification as historical.

The launch-only route had emitted a tracked concurrent-input failure, causing the command to recapture and retry six times against the same published host. It now reports the bounded underlying stale-host verdict directly. Genuine input churn keeps its original retry identity. The normal playground route keeps its authenticated stale-host refresh and rebuild. The neutral fixture was first red in `20261209T120304942Z-93167-a611pt`. The repaired host suite passed four tests and 38 assertions in `20261209T120359449Z-94512-67457m`, using SQLite as an independent classification oracle.

A new normal playground build is queued under the existing 2,048 MB admission with one Cargo job, run `20261209T120433896Z-95285-rrw1v6`. It retains the strict freshness gate. This is separate from the green isolated Chromium runtime and the historical 52-verdict app check.

## Changed files

- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔁️host-stale/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔁️host-stale/🧪️tests/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔁️host-stale/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts`
