# Native gates 2026-12-14 (interim, paused)

Driver `rust-gates-run.sh` (pid 18873) is SIGSTOPped by the coordinator (ENOSPC on the rust image); no new cargo is started until the next coordinator message. A killed cargo shows a failure status = infra, rerun.

## Gate status
| Gate | Status |
|---|---|
| catalog-json-oracle | pass (earlier direct-cargo run) |
| shared-typed-operations | pass, 29/29 (earlier direct-cargo run, after the two anchor fixes) |
| ext-metal / ext-wood / ext-robotic / ext-concrete | unit failures fixed in source; descriptors regenerated; admitted rerun pending (killed by ENOSPC/stop) |
| bridge | not yet run to completion |
| process3d (stock_edit, presence, tutorial) | owned by process3d agent |
| hub, hub-descriptor, demonstrator-descriptor | pending: demonstrator/process regen failed (ENOSPC, then process3d compile errors); rerun after compile-integration GREEN |
| TS process-js:test | bun native 12/12 earlier; config-pack test may fail again until per-extension contribution delivery lands (cap back to 512 KiB, owned by another agent) |
| TS typecheck | blocked: typegen fails on native storage journal line 4 (`.cache/b/n/m/storage-events.jsonl`), infra, being fixed by another agent |

## Root causes fixed
- Bare cargo refused (`.cargo/config.toml` rustc ingress script) and warden SIGTERMs unadmitted cargo: scripts now use `repo cargo --store=shared`.
- Catalog compile errors: integer literals at f64 positions in `length(`/`parameter(`; missing `ParameterUnit::Angle` argument (metal includedAngle).
- Catalog data vs unit tests: zero duration rates/setups made positive; ~14 parameter minimums snapped to the step grid (angle `parameter(` max/min mix-up I introduced was repaired); metal includedAngle grid.
- Robotic: `toolEnvelope` rule + `toolRadius` parameter (fixture-required); test exempts vertical (ThroughProfile/TwistDrill) recipes from toolTilt.
- Concrete: `overlap` rule + `insertSpacing` parameter (fixture-required).
- catalog-json oracle: recipe check handles enum/bool/array recipe fields.
- typed-operations source anchors: `.await` token match, `abort_deferred(window)`.
- Descriptors regenerated and verified: metal (camelCase from source), wood, robotic, concrete.

## Changed files
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/{🔩️metal,🪵️wood,🤖️robotic,🧱️concrete}/🦀️.rs` and their `🧩️component/🔣️.json` + `🛂️.descriptor.semio`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🧪️tests/🔬️catalog-json/🦀️.rs`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧾️source-rejection-anchors-and-host-lane/🦀️.rs`
- ticket scripts: `rust-gates-run.sh`, `regen-descriptors.sh`, `fix-catalog-float-literals.py`
