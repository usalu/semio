# Pending Verifications (2026-12-04)

Checks that could not run on the memory-starved host while the Play release ran. Run each once the release finishes.

| Change | Command | Status |
|---|---|---|
| Snapshot inventory fix (`📸️snapshot/📌️read/🟦️.ts`) | `repo typecheck -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📌️read/🟦️.ts"` | tests pass (6, 14); typecheck killed by memory |
| Spotlight exclusion (`🏠️machine-state`, `📸️snapshot`, `🎭️stage-run`) | `repo typecheck` on the changed files | tests pass (14, 35); typecheck failed only on unrelated test typing, since fixed |
| Frozen execution (`📸️snapshot/🎯️source`, door `--source`) | the Play release itself | source test typechecks; fixture 7/7 |
| Energy snapshot-state crate | `repo cargo --store=shared --configuration=release -- build -p semio-s-artifact-energy-model-snapshot-state --target wasm32-wasip2` and snapshot-tests | `repo limits` clean; compile killed by warden |
| WFC fill crates, procedural schema descriptor | covered by the Play release; then crate tests | `repo limits` clean |
| Architect schema TS split | `repo typecheck` on the architect `🧬️schema` folder | not run |
| Lock-untracked limits checker fix | `repo test-file` on the limits lock fixture | not run |
| Snapshot digest test (`📸️snapshot/🧮️digest/🧪️tests/🟦️.ts`) | expects a 2-argument `snapshotDigestV1` (executable classification); implementation takes 1 | owned by another in-flight change |
| Snapshot lane reconcile (`📸️snapshot/⏩️advance/🟦️.ts`) | `repo typecheck` on the changed files | tests pass (42, 37, 18); typecheck queued |
| Edit-health lane observes descendants (`host-capacity/📡️sampling`, `edit-health/🔌️adapters`) | `repo test-file` on `host-capacity/🧪️tests/👁️descendants` and the edit-health tests; `repo typecheck` | not run (paused for release) |
| Graph slice resume and post-owner peak (`🕸️graph/📥️load`, `🪪️owner-vouch`, seal, discovery; stage `/private/tmp/claude-501/stg1`) | stage projection test, both typechecks, `repo land` | earlier tests and seal-digest pass; land pending |
| Snapshot lockfile batch refresh, `.nx` lane link (`🦀️cargo/📥️dependencies/🟦️.ts`, `snapshot-locks` and `nx-installation` tests) | `repo typecheck` once generated outputs are fresh | tests pass (1, 2); typecheck not run |
| Lane dependency binding (`📸️snapshot/📌️read`) | `repo typecheck` | tests pass; typecheck passed earlier |
| `workspace:deps-wasm` cache correctness | A cached "Successfully ran target deps-wasm" (12-04) left no `wasm-bindgen` in `.cache/b/r/m/cargo/home/bin`, and the release failed in `flow-wasm`. The task's installed tool is not a declared or restored output, so a cache hit is unsound. Declare the tool as an output, or make the task uncacheable / verify its tool on hit | follow-up |
