# Dev command memory grant (2026-12-14)

## Cause
Root `📜️script.ts` booked the flat script-class grant (768 MB) for every command that was not a resident stdio service. `dev playground` runs the catalog refresh, cargo-preparation generate and source-cut orchestration in its own parent process. The warden measured 2219 MB (launch 7) and 1185 MB (launch 8) against that 768 MB grant and cancelled it.

## Fix (schema-first, reuses the recorded-peak mechanism)
- Schema `🏗️build/🌡️host-capacity/🛰️resident-servers/🧬️schema/🔣️.json`: new row field `parentMegabytes`, the parent-process footprint of a root command that outgrows the flat grant.
- Table `🛰️resident-servers/🔣️.json`: `dev playground` row gets `parentMegabytes: 2816` (measured 2219 MB at kill, about 27 % margin).
- `🛰️resident-servers/🟦️.ts`: `rootCommandParentMegabytesV1`, `rootCommandLineageV1` (class `root-command` plus leading words), `rootCommandReservationV1`. It books the authored prior until the class measured its own peak. It then books that measured peak with the estimates margin, never under the flat grant. This follows `residentServiceReservationV1` and `hostClassBoundV1`.
- `🏗️build/🌡️host-capacity/🟦️.ts`: `withRootCommandCapacityV1` accepts `learnParent` (lineage). New `learnRootCommandPeakV1` records the peak of the root process itself (`process.resourceUsage().maxRSS`, KB on every platform) via `recordHostOutcomeV1`. It uses the process peak, not the grant's tree peak, because the tree includes compiler children that book their own grants.
- `📜️script.ts`: passes `megabytes` and `learnParent` when the row has `parentMegabytes`.

## Tests
- Corpus `🧪️tests/🧫️fixtures/🔣️.json` plus corpus schema: every row now has `parentMegabytes`. Added the `--source-cut` playground row and a `--` boundary row.
- Python oracle `🐍️oracle/🐍️.py` gained a `parent` mode, so the corpus is cross-checked against an independent implementation.
- New test in `🧪️tests/🟦️.ts`: prior is booked on an empty store. Non-playground commands get undefined. After 5 learned samples of 3600 MB the reservation is at least 3600 MB and shared across the `dev playground sourcing` class. A learned low peak never goes under the flat grant.
- `repo test-file …/🛰️resident-servers/🧪️tests/🟦️.ts`: 9 pass, 0 fail. This was the only test run, given the memory emergency. The wider capacity and registry suites were not run, so that part is open.

## Catalog refresh
It is already incremental: a receipt with recorded inputs and a digest (`📇️registry/🧾️catalog-receipt`, `📽️projection/🟦️.ts`, freshness test `🔁️catalog-freshness`). It regenerates because others keep editing inputs. I did not change it, to avoid correctness risk.

## Open
- The next launch needs a restart to pick up the 2816 MB grant. Admission may queue on this host, since available is about 3.3 GB against a 3.3 GB floor. Playground is `background`, so its handshake does not wait.
- If the warden kills the root before it ends, nothing is learned (no `finally`). The authored prior then stands.
- Launch 8 died in `[cargo-preparation] … generate` within the same parent. The same grant covers it. Any child that process spawns still needs its own grant.
