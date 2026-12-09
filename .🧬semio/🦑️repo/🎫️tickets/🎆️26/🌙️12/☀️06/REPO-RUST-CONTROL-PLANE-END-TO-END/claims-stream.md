# 🏷️ Claims Stream (A): fast `repo claim list`

## Changed files
- `🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🦀️.rs` (Directories: `observe`, `offline`, `model`; reads via read model)
- `🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🗃️read-model/🦀️.rs` (new: snapshot per source folder, bounded parallel `gather`, deadline, cancellation, retention skip, offline replay)
- `🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🧬️schema/🔣️.json` (policy: readConcurrency 32, readDeadlineMilliseconds 2500, modelRefreshMilliseconds, modelDirectory/modelFile; `Read` + fixture `reads`)
- `🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🧪️tests/🦀️.rs`, `🧪️tests/🐍️.py`, `🧪️tests/🧫️fixtures/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏷️claims/⌨️command/🦀️.rs` (model path, offline mode, cancellation, progress on stderr, stale note/JSON `stale`, no run record for list/who)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏷️claims/🧬️schema/🔣️.json` (texts `read.stale`, `read.progress`, en+de)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🗂️plane/📥️read/🦀️.rs` (new `Directories` fields, behaviour unchanged; stream E can adopt `observe`)

## Design
Events older than `retentionMilliseconds` (24 h, filename timestamp prefix) are never read. Per source folder the model (`.cache/f/claim-model/index.json`) keeps the parsed events by file name; a read lists all origin folders in parallel (names only), fetches only unseen names newest-first on a 32-worker pool, drops vanished names, and saves atomically. Deadline 2.5 s or terminal interrupt: returns what is known with a staleness warning (pending counts); the fetched part is saved so the next call converges. Store unreachable (probe not ok) or origin listing failing: replays the model with age note instead of hanging. `list`/`who` write no run record (also guarded in `try_run`, besides the catalogue query effect).

## Measurements (debug build, NFS fleet store, 1,207 files)
- before (installed binary): 40-70 s, run record written
- cold (model deleted): 2.69 s, partial with warning (29 events pending), then 0.17 s, then 0.09 s warm
- warm: 0.09 s; no new `.cache/f/runs` entries

## Tests
`cargo test -p semio-framework-repo-cli --lib file_claims`: 3 passed (fold fixture, fixture `reads` retention/damaged, warm-fetch-only-new + offline replay + cancel). `python3 🧪️tests/🐍️.py`: 0 mismatches (independent oracle of `reads`). The TS fixture schema test was not run (no bun available); TS reader does not implement retention/read model yet. Built with native cargo using overrides (`build.rustc=rustc`, no wrapper, scratch target dir) because `repo cargo` is broken.
