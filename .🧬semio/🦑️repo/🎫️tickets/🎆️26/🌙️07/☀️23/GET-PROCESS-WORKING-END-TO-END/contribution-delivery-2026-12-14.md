# Contribution delivery in bounded units, 2026-12-14

Status: implemented; TS verified; Rust NOT yet compiled or run (ENOSPC on the shared store, then coordinator PAUSE).

## Problem
The four shipped process extensions (wood, concrete, metal, robotic) total 597 923 bytes of scoped pack JSON. One `setContributions` command is capped at `CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES` (512 KiB), so the installer dropped the last entry silently; raising the cap made the single install exceed the fixture turn bound.

## Decision implemented
Keep the per-command cap. Deliver the pack as successive bounded units: whole entries only, one command per unit, each unit's command wire within the cap. A single contribution above the cap is refused with a localized (en, de) notice naming its extension; the rest still installs. Never silent.

## Protocol (schema-first)
- Command `setContributions` of the process3d app now declares `unit` and `unitCount` (struct `set_contributions::SetContributions { json, unit, unit_count }`; the manifest arguments are generated from it). An app opts into unit delivery by declaring `unitCount`; apps declaring `pageCount` (flow, generation3d: raw text pages) and apps declaring neither keep their command unchanged.
- Config events: `SetContributions` (unit 0: opens a run and replaces the roster, also the inverse of any contributions event) and the new `AddContributions` (unit > 0: extends the roster textually, cost = unit size, no re-parse). `extend_contributions_json` in the config crate.
- Framework declaration: `OriginalHostConfigurationDeclaration.mutation` became `fn(String, OriginalContributionUnit) -> M`; the host emission reads `unit`/`unitCount` from the command arguments (default 0 of 1). cad and sourcing ignore the unit.
- Lanes: `PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES` (= command cap) bounds one unit, the projection output and the resumable output cap; `PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES` (= unit x `PROCESS3D_CONFIG_CONTRIBUTIONS_LANE_UNITS` = 4) bounds the retained roster.

## Host
- Kernel TS `🧾️contributions-json`: `CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES` (twin of the Rust constant, pinned equal by test), `splitContributionsPack` (verbatim entry text, exact escaped wire size, greedy host order), `contributionRefusalNotice(refusal, locale)` (en, de), `appCommandTakesUnitRun`.
- ShellHost `useContributionsAndRefresh` install: for apps with `unitCount` it sends the units as successive commands (stops when the instance is retired = cancellation; each unit is its own turn, so the shell stays responsive), refusals dispatch a localized transient notice and a console error.
- Browser (wgpu) host `pushScopedContributions`: same splitting; `wgpuSetContributionsCommand` takes an optional unit address; refusals are logged localized by the slim view locale.
- Rust twin `split_contribution_units` / `contribution_refusals` / `contribution_refusal_fault` in the process3d kit (notice `process3d.contributions.too-large`, en and de in `process3d_fault_notices`); `installable_contributions` is linear now (it re-encoded the growing roster per entry before) and no longer drops silently: its refused entries are reported by `contribution_refusals`, and the command handler returns the localized fault.
- Harness `install_contributions` delivers a pack like the host (units); `install_contribution_unit` installs one.

## Tests
- Language-agnostic fixture `🧰️framework/🔨️modules/🎠️kernel/🧾️contributions-json/🧪️tests/🧫️fixtures/🔣️.json` (cases: empty, one unit, greedy cut, escape doubling, multibyte, single oversize refused, only oversize). Expected partitions were computed by an independent Python implementation; the TS test (`🎠️kernel/🧪️tests/🔬️contributions-delivery`) and the Rust test (`the_unit_splitter_matches_the_shared_delivery_fixture`) both assert them; TS also checks every unit against the real `JSON.stringify` wire size.
- Rust (`🧩️contributions-and-examples`): `the_four_shipped_extensions_install_as_successive_bounded_units` (all 4 catalogs, in host order, each unit through the fixture turn bound), `a_new_unit_run_replaces_the_previous_roster`, `an_oversize_single_contribution_is_refused_with_a_localized_notice`, plus the updated admission and output-cap laws.
- TS: `consumed-topics-for-app` (process3d pack as units within budget), process `bridge-hub-fixtures` ("accepts the complete shipped machine catalog pack as bounded units").
- Measured with the shipped descriptors: 2 units of 323 243 and 274 681 bytes.

## Not done / notes
- Progress: the host delivers units sequentially and each unit is its own turn; there is no dedicated progress event (two units only).
- `✏️editor/🕹️play/🪟️editor-impl/🦀️.rs` is above the 62341-byte source limit (66 372) independent of this change (my edit there is about 200 bytes); the other agent's split owns it.
- The shared cargo store (18 GiB image) filled up repeatedly under concurrent builds (ENOSPC); see Verification.

## Verification
- TS, passing: kernel `contributions-delivery` (fixture cases, wire sizes, localized refusal, unit opt-in) and `consumed-topics-for-app` (24 tests, vitest with an ad-hoc config because `repo run @semio-tech/framework-kernel:test` died on an unrelated native storage journal error); process `bridge-hub-fixtures` (7, bun); engine `contributions-push` and `wgpu-extension-dispatch` (31). A node run of the splitter over the real descriptors gives 2 units (323 243 and 274 681 bytes), no refusal.
- Rust, NOT verified: `process3d_editor_unit`, `process3d_panels_workshop`, `process3d_undo_latency` and the plugin crate tests were attempted four times through `repo cargo --store=shared --configuration=prototype` (`$T/🗑️generated/cd-unit*.txt`, gate `$T/cd-gate.sh`) and all died with ENOSPC in the 18 GiB `.cache/b/r/m` image (store dir rebuilt from scratch under concurrent builds). Not run again after the coordinator's PAUSE. Re-run: `$T/cd-gate.sh NAME --test process3d_editor_unit` (then `process3d_panels_workshop`, `process3d_undo_latency`, and `-p semio-plugin-decl-emission`/job host emission tests).
- Likely compile fixes to expect on first build: imports of the new kit names in test roots, `Fault.code` access in the new refusal test, unused-import warnings in the editor-impl.

## Update after GREEN
The cap docstring is tidied. After the coordinator's GREEN, `cd-gate.sh u5 --test process3d_editor_unit` was started (log `🗑️generated/cd-u5.txt`, status line `cd-u5` in `🗑️generated/rust-gates-status.txt`). It has waited more than 20 minutes in the `repo cargo` capacity queue ("not enough free memory", behind other agents' cargo runs) and has not compiled yet. The gate is still running detached; the Rust results (editor_unit, then panels_workshop, undo_latency, plugin crate tests) are therefore still outstanding.

## Rust run result (cd-u5, 06:59)
`process3d_editor_unit` left the capacity queue and compiled for about 90 minutes, then failed with ENOSPC again (`semio-framework-value-retained-clone`, `semio-framework-io-base64`): the grown image `.cache/b/r/m` (27 GiB) is full (31 MiB free) with six build lane directories (`d`, `p0e337`, `p4275c`, `p4c250`, `pc9d4f`, `pf851a`) of concurrent agents, so the run never reached the process3d crates; no Rust test result exists yet. No design failure observed. Blocker: the shared image needs a gc of the other lanes (not mine to delete) before `$T/cd-gate.sh NAME --test process3d_editor_unit` can complete.

## Retry driver (cd-drive.sh)
`$T/cd-drive.sh` runs `process3d_editor_unit`, `process3d_panels_workshop`, `process3d_undo_latency` and the plugin crates (`semio-plugin-host-configuration`, `semio-plugin-decl-emission`) in sequence with `--parallelism=2`, retrying a target up to 6 times on ENOSPC after waiting for 8 GiB free; results in `🗑️generated/cd-drive.txt`, per-try logs `cd-NAME-N.txt`. Tries 1 to 4 of `process3d_editor_unit` (07:39, 07:49, 08:10, 09:15) all died with ENOSPC in dependency crates (syn, manifest-arg-schema, dsl-record-model) while other agents refilled the image (it grew from 27 to 40 GiB and filled again); each try also queued 20 to 60 minutes for memory. No process3d crate has compiled yet, so there is still no Rust test result and no design failure observed.

## Boot refusal on setContributions (d14 machines-all)

- Root cause 1 (source): process3d `create_process3d_app` re-declares `setContributions` through `.command_args("setContributions", ...)` with only `json`, which overrides the `.with_args` on the command definition. The unit protocol sends `unit` and `unitCount`, so they were undeclared. Fixed: `unit` and `unitCount` are now declared as optional index args in that `command_args` call. The republished descriptor (receipt semantic sha 3326f9e2...) lists `json`, `unit`, `unitCount`.
- Root cause 2 (environment): the dev server on 6022 serves the plugin module from a copy taken at boot (receipt wasmSha f0f6ded... versus the published d28232a.../newer), so every rerun still ran the old wasm. It must be restarted to serve the new publish.
- Diagnosability: `PackRefusal` variants without a message (BadMagic, Truncated, LimitExceeded, NonCanonical, ...) now name their reason in `OriginalCommandPackFailure::domain_message` (`👷️job/🛬️receiving/⚠️failure.rs`) instead of the generic "original intrinsic command refusal".
- Status: the restarted dev server is queued behind `repo capacity run` memory admission (needs 4096 MB, about 700 MB spare). `machines-all` must be rerun once it is up.
