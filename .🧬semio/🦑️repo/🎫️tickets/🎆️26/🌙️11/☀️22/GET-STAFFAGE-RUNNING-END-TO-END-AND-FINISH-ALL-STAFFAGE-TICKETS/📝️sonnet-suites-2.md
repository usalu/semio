# 📝️ sonnet-suites-2 (2026-12-13)

Status: interim. Catalog-silhouette (23 files) and model-catalog (80 files) runs in progress (`🗑️generated/sonnet-suites-2/{sil,mc}.json`, script `🧰️sonnet-suites/run-group.sh`).

## 1. Oracle registry

`S/🔮️oracles/🔣️.json` checked against every `@oracle-*`, `@capability-*`, `@no-oracle-*` tag of every `🥒️.feature` under S (including `🌐️site` and `🎯️targets`): 135 oracles, 136 capabilities. Nothing is missing: loft-shape, clip-keys, `numpy-staffage-moment-balance`, the Vite externalized oracle (`vite-staffage-browser-externalized`), rollup deferred-payload, dwg/dimension/lateral-spread, keyer/sway entries all resolve. `input-subject-raw` is a subject tag, `staffage-bounded-model-export` is covered by a `noOracleDecisions` row. No edit needed.

## 2. Results so far

| Folder | Result |
| --- | --- |
| ⚖️moment-balance | pass (8) |
| 🎭️style-paint | pass (18) after removing stale files (below) |
| 🎭️style-scales | pass (16) |
| 🎭️style-schema | pass (8) |
| 🎭️style-volumes | pass (22) |

Fixed: `🎭️style-paint` failed `testing/taxonomy` with three unknown files inside the test case, stale copies the 10:44 reset brought back: `🧰️shapely-dots.py` (no reader anywhere), `📕️pdf-reference.py`, `📕️pdf-pattern.py` (live successors in `🧰️support/🐍️oracles/`, which the test imports). Deleted (copies in `🗑️generated/sonnet-suites-2/stale-style-paint/`).
