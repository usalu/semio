# EN 1997 mutations and energy hub carve (2026-11-29)

## Cause

The five-component publication (`publish-norm-all.sh`, run 1) was refused at the end: `semio-s-artifact-norm-en1997-mutations` (wasm32-wasip2 lib) peaked at 1,635 MB and `semio-hub-norm-energy` (lib) at 2,069 MB, above the 1,536 MB library budget and not on the carving list. The two "could not compile" lines sit directly beside the breaches (no `error[` line in the log; the units were ended by the ceiling gate, not by compile errors).

## EN 1997 mutations: grouped dispatch

- `grouped-mutations-convert.py` now handles tagged roots (`#[value(tag = "mutation", rename_all = "camelCase")]`): each group repeats the tag, the root becomes `#[value(grouped, tag = "mutation")]` over `serde(untagged)` with `order = KINDS`; `KINDS` and the flat wire encoding are unchanged; the `edit_rules` mount of the root is preserved.
- Applied to EN 1997: 207 leaves in 42 groups (largest 8). Eight group crates were added to the aggregate manifest (with `test-support` forwarding) and the four lock files that hold the aggregate.
- `grouped-mutations-callers.py` rewrites `En1997Mutation::Leaf(x)` to `En1997Mutation::Group(GroupMutation::Leaf(x))`: text codec (print and parse arms), text, binary, diff and root unit tests. The family crate gained a dev-dependency on `mut-foundations-more` (the diff test imports its group).
- Measured: `semio_s_artifact_norm_en1997_mutations` wasm32-wasip2 prototype 982 MiB (was 1,635 MB), below 1,536 MB.
- Native: `check --tests` of the aggregate passes; `test --no-run --workspace --all-targets` of the EN 1997 workspace compiles (exit 0). Native laws of the aggregate lib: 15 pass, 2 fail. `every_variant_registers_an_approved_semantic_descriptor` (kinds 207 against 154 samples) fails identically on the committed pre-carve test (154 samples), so it is not caused by the carve. `every_demo_case_resolves_its_ids_and_is_accepted` is the catalogue demo-document issue another agent owns. Round trips (text, inverse, payload law, document text through the store) pass.

## Energy hub

The hub lib instantiated, per app, the whole instance runtime with the `SemioMembers` authority generics a second time (`with_registry` in the builder factory) next to the app crate's dispatch.

- Plugin builder: `AppRegistration`, `editor_registration`, `viewer_registration`, `AppCreate` (marker with associated `App`), `editor_instance`, `viewer_instance` and `PluginBuilder::registered::<Marker>(registration)`. `editor::<E>` and `viewer::<V>` use the same code path, so the other hubs are unchanged.
- New crates `semio-hub-norm-energy-din18599-{editor,viewer}-registration` (`🗃️apps/⚡️din18599/{✏️editor,👁️viewer}/🪪️registration`): registration plus the instance marker, compiled apart from the dispatch enum crates. The hub lib only wires `.registered::<…Create>(registration())`. DIN 16798, DIN V 18599 and DIN 4108 composition wiring is untouched.
- Hub `Cargo.toml` (members, workspace deps), `Cargo.lock` and `📋️build-owners.json` updated.
- Measured (one worker, `repo cargo … build --target wasm32-wasip2`, prototype): lib 795 MiB (was 2,069 MB); editor registration 1,191 MiB; viewer registration 1,185 MiB; app crates 1,601 / 1,702 MiB (floor of one instantiation, covered by the `norm-hub-apps` family budget of 2,057 MB, as before); all below or inside their budgets. The first variant (registration inside the app crate) measured 2,091 / 2,017 MiB and was rejected.

## Pre-check of the closure

From run 1: every unit above 1,536 MB other than the two breaches is on the carving list or inside the `norm-hub-apps` family (`semio_hub_norm_eurocode` 1,587 against 1,810; `semio_plugin_actor_input_decoder/_wire` listed). The five finals are on the lean prototype list and budgeted at 4,096 MB (materials 2.84 GiB, norm 2.70, structural 2.03 measured); the `norm-eurocode` and `norm-energy` finals were not linked in run 1 and are unmeasured. The 7,465 MB figure for the eurocode final is not in run 1's log.

## Files

Ticket: `grouped-mutations-convert.py`, `grouped-mutations-callers.py`, `carve-en1997-energy-run.sh`, `carve-measure-chain.sh`, this report. Source: EN 1997 mutations aggregate and its 42 group crates, the family and aggregate manifests and locks, the listed callers and tests; plugin builder and `semio_plugin` export; energy hub lib, two app crates, two new registration crates, hub manifest, lock and build owners. Generated logs: `🗑️generated/carve-2026-11-29`.
