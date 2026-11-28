# Norm Base Hub: Unit Ceiling and Final Link (2026-11-27)

## Cause

1. `semio-hub-norm` (lib, wasm32-wasip2, prototype) peaked at 3,395 MB (3,222 MB in the attempt before). The crate is 6.5 KB of source: one `dyn_enum_close!` fleet of eight `VcsArtifactApp<EditorApp<X>>` / `VcsArtifactApp<ViewerApp<X>>` instantiations (DIN 4108, DIN 16798, ISO 16757, VDI 3805, each editor and viewer) and one `PluginBuilder` chain. The memory is monomorphization: the dispatch of the whole instance runtime (`PluginApp` methods, `with_registry`, factories, codecs) instantiated eight times in one compilation unit, about 400 MB per app. `semio-hub-process` (two apps) and `semio-hub-norm-eurocode-structural` (carved already) stay below the 1,536 MB library budget, which fits the per-app estimate.
2. The final `semio-hub-norm-component` was cancelled by the **host warden**, not by the admission broker and not by a grant: `alarms.jsonl` of the warden (`~/Library/Caches/semio/host-capacity/warden`) holds `action cancel, reason ceiling, kind local-unit, megabytes 4107, ceiling {unit semio_hub_norm_component|wasm32-wasip2, kind final, megabytes 4096, listed false}` at pressure `warn`. The `local-unit` kind signals SIGTERM (exit 143); the driver prints "ended by SIGTERM ... 4.01 GiB". The cap is the static final budget of the 16g class (4,096 MB) because the unit is not on the carving list.
3. Why the final needs 4+ GB: it was linked with the `prototype-component` row (`opt-level s`, 16 codegen units, **`lto=thin`**, serial back end), and the thin-LTO stage holds the bitcode of the whole 817-unit closure. The unit history already held a completed run at 4,176 MiB (198 s) and the learned peak file of the final says 4,775 MB (`b4f1b13ac4_semio_hub_norm_component.peak`), so every attempt was a coin toss against the ceiling and the host pressure. Same mechanism as the sourcing hub final (`🪚️hub-component-carving.md` of SOURCING-END-TO-END: 5,519 MB thin versus 2,523 MB lean).
4. The forecast never learned from the kill: `recordCompletedUnit` of the component pass dropped every unit with `exit != 0`, so a final cancelled at its ceiling left no observation and the next admission sized it from stale evidence.

## Fixes

### (1) Carve `semio-hub-norm` along its domain taxonomy (precedent: `norm/🧩️extensions/📓️eurocode-structural/🗃️apps/*`)

Eight new app crates under `🌎️hub/🧩️compositions/📕️norm/🗃️apps/<family>/<role>/📦️packages/🦀️rust`, one instantiation of the instance runtime each, mounted by the lib of `<role>/🦀️.rs`:

| crate | enum |
|---|---|
| `semio-hub-norm-din4108-editor` / `-viewer` (`🧱️din4108`) | `Din4108EditorApp` / `Din4108ViewerApp` |
| `semio-hub-norm-din16798-editor` / `-viewer` (`🌬️din16798`) | `Din16798EditorApp` / `Din16798ViewerApp` |
| `semio-hub-norm-iso16757-editor` / `-viewer` (`📇️iso16757`) | `Iso16757EditorApp` / `Iso16757ViewerApp` |
| `semio-hub-norm-vdi3805-editor` / `-viewer` (`🏭️vdi3805`) | `Vdi3805EditorApp` / `Vdi3805ViewerApp` |

`🦀️.rs` of the hub: `NormApps` now wraps the eight app enums; `apps_from_instance!` routes each `VcsArtifactApp<..>` instance into the crate that compiles it (`PluginBuilder::editor/viewer` still gets `NormApps: From<instance>`). Registration, artifact declarations, activations and requests are unchanged. No caller changed: `semio_hub_norm::plugin` and `NormApps` keep their names (the component entry, `🧩️component/🦀️.rs`, is untouched).

Updated: `📦️packages/🦀️rust/Cargo.toml` of the hub (eight dependencies), `🌎️hub/Cargo.toml` (eight workspace members, eight workspace dependencies), `🌎️hub/Cargo.lock` (eight packages, eight hub dependencies), `📋️build-owners.json` (eight owner rows).

### (2) The final

- **Policy (root fix).** `semio-hub-norm-component` joins `Protocol.leanCompositions.prototype` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json`, next to the bim, draw, procedural and sourcing finals. Its prototype pass then resolves to `component-lean` (`lto off`, `opt-level s`, 16 codegen units, no debug info, serial back end): no thin-LTO bitcode of the closure in memory, `wasm-ld` only gc-sections. The component rows already have `debug 0` and `strip symbols`, so debug info was not a factor. The lean row also gives the final its own profile key, so the stale learned 4,775 MB of the thin row no longer applies and the cold component forecast is used. Test: `🧪️tests/🟦️.ts` of the profile owner, "the norm base component final links under the lean prototype row" (single `-p` of the norm base final resolves to `component-lean`; the energy final and a two-package request keep `prototype-component`).
- **Forecast and cap learn from the kill.** New `unitCeilingCancelledV1` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`: a unit with exit 143 whose peak is above its runtime ceiling (budget of its kind, or its carving budget) is a ceiling cancel. `unitObservationV1` and `localUnitObservationV1` now record such a unit at the peak it reached (a lower bound), and `recordCompletedUnit` in `🧩️component-pass/🟦️.ts` no longer drops failed units before asking (every other failed unit and every cached unit still yields no observation). The next admission then predicts above the ceiling and `unitBeyondHostV1` queues the unit for a larger machine instead of killing it at 4,096 MB again. The ceiling stays a law (the carving list is the only place that raises a cap, and it may only shrink); a measured final above 4,096 MB after the lean row is declared there with its measured peak, not learned silently. Test: `🧪️tests/🪓️ceiling-cancel/` (corpus, schema, independent Python oracle `🐍️.py`, 10 cases: cancelled above the final budget, exactly at it, library above its budget, SIGKILL, SIGTERM below budget, carved final above and below its carving budget, success, cached, compile error), 3 tests pass; the existing `🧢️unit-ceiling` (11) and admission (18) suites pass.

## Not done / follow-up for the coordinator

- The changed profile policy changes the lean-list part of the profile plan digest; the first norm base publication after this builds the final with the lean row (no stale thin-LTO artifact is reused).
- If the lean final still measures above 4,096 MB, add a `Policy.unitCeiling.carving` entry for `semio_hub_norm_component|wasm32-wasip2` (action `serial-backend`, budget at most 110 percent of the measured peak) in the admission schema; none was added because nothing measured justifies it (the sourcing lean final measured 2,523 MB for a larger closure).

## Measurement

See the table below (one worker, through `repo capacity run`, `repo cargo --offload=never --store=shared --configuration=prototype --parallelism=1 build --offline --locked -p … --target wasm32-wasip2`, script `hub-norm-measure.sh`, logs in `🗑️generated/hub-norm-unit-ceiling`). Peaks are `peakRssBytes` of the `miss` records in `.cache/b/r/m/u/x/*.jsonl` (`en1995-peak.py <crate>`).

### Carved app crates (measured, one worker, `repo capacity run --memory=2663 --cpu=1`, exit 0)

One `repo cargo ... build -p <the eight app crates> --target wasm32-wasip2` (`hub-norm-measure.sh apps2`, 814 units, 776 compiled here, cold lane): the lane had to be rebuilt from the framework up because `repo cargo` (row `prototype-wasm`, opt-level 1) shares nothing with the component driver lane. Library budget 1,536 MB.

| unit | peak (MiB) | wall |
|---|---|---|
| `semio_hub_norm_iso16757_editor` | 1,381 | 53 s |
| `semio_hub_norm_vdi3805_viewer` | 1,362 | 54 s |
| `semio_hub_norm_din4108_viewer` | 1,359 | 54 s |
| `semio_hub_norm_din16798_editor` | 1,344 | 53 s |
| `semio_hub_norm_vdi3805_editor` | 1,290 | 46 s |
| `semio_hub_norm_din16798_viewer` | 1,271 | 54 s |
| `semio_hub_norm_iso16757_viewer` | 1,271 | 55 s |
| `semio_hub_norm_din4108_editor` | 1,239 | 49 s |

All eight are below 1,536 MB. The uncarved crate measured 3,395 MB (component driver, `opt-level s`); the apps cost about 1.3 GB each because the instance runtime instantiation is mostly per app, so nothing is saved by merging pairs, and one fleet crate per family would be about 2.6 GB (over budget): the per-role split is the smallest carve that clears the ceiling.

### Remaining hub lib (`semio-hub-norm`, now builder and routing only): measured 1,445 MiB (47 s) after the gate cleared, below 1,536 MB (tight: at `opt-level 1`; the driver's `opt-level s` may differ). The final: not built

The follow-up `hub-norm-measure.sh hub 2663 semio-hub-norm` waited more than 50 minutes behind a peer grant written in a newer on-disk format, then ran (exit 0): 1,445 MiB, so no further hoisting of `.editor::<E>` is needed. The final was not built (the coordinator's chain does that); its expected peak under the lean row is about 2.5 GB (sourcing hub final, larger closure, 2,523 MB) against the 4,096 MB ceiling.

## Other findings fixed on the way

- The eight new app crates, and the six already existing `semio-hub-norm-eurocode-structural-en199{2,3,4}-{editor,viewer}` crates (copied from the same template, never built before), declared only `semio-plugin`, `semio-framework-dispatch-macros` and the artifact crate; `dyn_enum_close!` expands to paths of `semio_framework`, `semio_framework_job`, `semio_framework_value` and `semio_os_kernel` (109 E0433 errors on the first measurement build). All fourteen manifests and their `Cargo.lock` entries now declare those four dependencies. Without this the structural step of `publish-chain.sh` would have failed too.

## Files

- New: `🌎️hub/🧩️compositions/📕️norm/🗃️apps/{🧱️din4108,🌬️din16798,📇️iso16757,🏭️vdi3805}/{✏️editor,👁️viewer}/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml}`; `🧪️tests/🪓️ceiling-cancel/{🟦️.ts,🐍️.py,🔣️.json,🧬️schema/🔣️.json}` of the admission owner; `hub-norm-measure.sh` (ticket).
- Updated: `🌎️hub/🧩️compositions/📕️norm/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`, `🌎️hub/Cargo.toml`, `🌎️hub/Cargo.lock`, `📋️build-owners.json`, the six structural app `Cargo.toml`, the profile schema `🔣️.json` and its test, admission `🟦️.ts`, component-pass `🟦️.ts`.
- Generated (delete when the queued hub build has finished): `🗑️generated/hub-norm-unit-ceiling`.

# Extension hubs and the profile-keyed forecast (coordinator follow-up, 2026-11-28)

## Extension hubs: analysis and carve

Per-app cost is the same everywhere (about 1.3 GB per `VcsArtifactApp<..>` instantiation measured on the base hub; the uncarved base hub of eight apps peaked at 3,395 MB, the energy hub of two apps at 2,668 MB, the eurocode hub of eight apps at 3,853 MB learned). Every extension hub with two or more apps in one unit therefore exceeds 1,536 MB:

| hub | apps | before | action |
|---|---|---|---|
| `semio-hub-norm-energy` | 2 (din18599 editor, viewer) | 2,668 MB (attempt 3), 2,157 MB earlier | carved into 2 app crates |
| `semio-hub-norm-eurocode` | 8 (en1990, 1991, 1997, 1998) | 3,853 MB learned | carved into 8 app crates |
| `semio-hub-norm-eurocode-materials` | 6 (en1995, 1996, 1999) | not recorded; 6 apps | carved into 6 app crates |
| `semio-hub-norm-eurocode-structural` | 6 (en1992, 1993, 1994) | already carved into app crates, but those manifests lacked four dependencies (same defect as the base hub, fixed on 2026-11-27) | no new carve; residual lib to be measured |

Carve (script `carve-extension-hubs.py` in the ticket, same template as the base hub): 16 new crates `semio-hub-norm-{energy|eurocode|eurocode-materials}-{family}-{editor|viewer}` under `🧩️extensions/<hub>/🗃️apps/<family>/{✏️editor,👁️viewer}/📦️packages/🦀️rust`, each with one `dyn_enum_close!` of one `VcsArtifactApp<..>`; the energy apps keep the explicit `<X as ArtifactEditor|ArtifactViewer>::Members` argument its fleet already used. Each hub's `🦀️.rs` wraps the app enums and routes the instances with `apps_from_instance!`; plugin identities, declarations, activations and requests are unchanged. Updated: the four hub manifests, `🌎️hub/Cargo.toml` (16 members, 16 workspace dependencies), `🌎️hub/Cargo.lock` (16 packages, the three hubs' dependency lists), `📋️build-owners.json` (16 rows).

## The final's forecast was keyed by the profile name, not the effective profile

Cause of "compiler needs an estimated 7518 MiB but its parent memory grant allows 4400 MiB": the history key of a unit is `<package>@<crate>|<target>|<profile>|<types>` and `<profile>` was the Cargo profile name (`prototype`) for every pass. A lean (no LTO) pass and a thin-LTO pass of the same crate share one key, so the lean final read the thin link's recorded peaks. Three readers leaked the thin peak:

1. the broker's exact-key history and its cold component model (`componentFinalPeaksV1(history, profile)`: quantile of every `prototype` final);
2. the driver's seeds of the fleet sizing (`componentFinalCratePeaksV1`, largest peak of a crate under any profile, written into the profile-keyed `.peak` file of the crate);
3. the local pass reservation (`componentPassPeakMegabytesV1`, by pass profile name).
The cold bound (`componentFinalBytes`, 6,144 MiB) is itself above the 4,400 MiB parent grant, so even an empty lean history would have been refused.

Fix (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build`):

- `unitHistoryProfileV1(profile, lto)` (admission): thin LTO keeps the plain profile name (earlier ledgers stay valid), every other setting becomes `<profile>+lto-<lto>`; `historyProfileLtoV1`, `unitKeyLtoV1` read it back.
- `passHistoryProfileV1(root, pass)` (component pass): resolves the LTO of a pass from the profile policy (target and package composition, the same function the compiler's selectors come from) and returns that history profile. The broker pass is registered with it, so the unit keys, the exact history, the cold component pool (`componentFinalKeyV1(key, profile)`), the recorded observations, the footprint planner (`componentBatchesV1`, new last argument) and the local reservation (`componentPassPeakMegabytesV1`) all use the same key.
- `componentFinalCratePeaksV1(history, profileOf)`: a seed counts only for rows of the profile segment the crate compiles with now (`ComponentPeakProfilesV1.historyProfileOf`, derived next to the profile-keyed `.peak` key by `componentPeakProfilesV1`). The offload `.peak` keys already hashed the rustc arguments, LTO included.
- Policy `componentLeanFinalBytes` (3,072 MiB, admission schema) is the cold bound of a final linked without LTO (`predictPeakBytesV1` `lean`, and the pass reservation): it fits the 4,400 MiB parent grant; measured lean finals are 2.5 GB (sourcing hub). Thin cold bound unchanged.
- Test `🧪️tests/🏷️history-profile` (corpus, schema; 7 tests pass): key naming, a lean key reads no thin rows and the reverse, seeds are profile-filtered, cold bounds against the 4,400 MiB grant, local reservation, and the pass profile follows the profile policy (energy final lean, other compositions plain). Also green: job-slots (11), component-pass (16), peak-profile (2), ceiling-cancel (3), profile policy (coordinator's 12/12, mine earlier).

## Measurement (one worker through `repo capacity run --memory=2663 --cpu=1`)

`hub-norm-measure.sh ext3` (energy and eurocode-materials app crates and hub libs, exit 0, `repo cargo ... build -p ... --target wasm32-wasip2`, row `prototype-wasm`; library budget 1,536 MB):

| unit | peak (MiB) | wall |
|---|---|---|
| `semio_hub_norm_energy` (hub lib; was 2,668 MB uncarved) | 1,701 | 58 s |
| `semio_hub_norm_energy_din18599_editor` | 1,615 | 73 s |
| `semio_hub_norm_energy_din18599_viewer` | 1,613 | 71 s |
| `semio_hub_norm_eurocode_materials_en1996_viewer` | 1,317 | 50 s |
| `semio_hub_norm_eurocode_materials_en1999_editor` / `_viewer` | 1,311 / 1,311 | 42 s |
| `semio_hub_norm_eurocode_materials_en1995_viewer` / `_editor` | 1,289 / 1,275 | 46 s |
| `semio_hub_norm_eurocode_materials_en1996_editor` | 1,288 | 48 s |
| `semio_hub_norm_eurocode_materials` (hub lib) | 1,267 | 50 s |

Materials: all nine units below 1,536 MB. Energy: the apps carry `SemioMembers` (explicit `Members` argument, member authority generics of `semio-s-artifact-stdio-semio`), which costs about 300 MB more per instantiation than the member-less families; the two apps and the residual hub lib stay above 1,536 MB after the carve, and no further split removes it (one instantiation per crate is the floor; the residual lib holds the `.editor::<E>`/`.viewer::<V>` factories of the same members). They are declared on the carving list as `split-app-fleet` with the measured peak, the way `semio_hub_process_editor_app` (1,900 MB) and `semio_hub_process_viewer_app` (1,642 MB) are: `semio_hub_norm_energy_din18599_editor` 1,615/1,777, `semio_hub_norm_energy_din18599_viewer` 1,613/1,775, `semio_hub_norm_energy` 1,701/1,872 (measured/budget, budget at most 110 percent). Against 2,668 MB the largest energy unit is 36 percent lower; remove the entries when a later run measures below 1,536 MB.

Not measured (blocked by peers' in-flight work, see below): the eurocode hub (8 app crates + lib) and the structural hub lib (its six app crates compile after the dependency fix, but the closure of en1994 does not build). Expected from the per-app costs of the base and materials hubs: about 1.3 GB per app crate and a residual lib of about 1.3-1.4 GB (materials 1,267, base 1,445). The admission suite passes (18 tests, 114 s under load; the earlier 420 s deadline hits were machine load).

Other: `Policy.unitCeiling.carving` already holds a peer's `semio_s_artifact_energy_model_initialization` entry of 10,271/11,298 MB, which fails the existing law "stays below the cap share of the physical memory" in `🧪️tests/🧢️unit-ceiling` (10 of 11 pass; the failing assertion is that entry, not mine).

## Blockers met on the way (not mine, not fixed)

- `semio_s_artifact_norm_en1991_diff` (wasm32-wasip2 lib) peaked at 1,827 MB and was cancelled by the warden under danger pressure ("above its library ceiling of 1536 MB, not on the carving list"): the eurocode publication (en1991) needs that crate carved or declared. Not touched.
- `semio-s-artifact-norm-en1994-inferences` does not compile: `🧮️compliance/🔥️fire-and-bridge/🦀️.rs` uses `semio_s_artifact_norm_en1994_checks_catalogue_fatigue`, which its manifest does not declare (a peer's in-flight en1994 change). It blocks the structural app crates and the structural hub.
- Peers' in-flight edits (`semio-framework-job` spawn-ack) broke the framework lane twice and invalidated cached units, so each measurement rerun recompiled about 700 units.
