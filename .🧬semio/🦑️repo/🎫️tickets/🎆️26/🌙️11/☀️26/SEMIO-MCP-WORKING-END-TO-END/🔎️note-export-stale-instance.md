# 🔎️ Note `artifact_export`: "mounted turn has stale instance, operation or generation" (2026-12-09)

## Symptom

`artifact_create` of an `s.note.note` succeeds. `artifact_export` then polls about 48 turns of `Pending 0/1`, each burning about 110 M fuel (stage `s4`/`phase7`), and on poll 50 ends `INTERNAL: runtime live cleanup faulted for instance 0: a prior step outcome faulted or was cancelled [prior-outcome] ... (last reading: prior outcome ended: mounted turn has stale instance, operation or generation; last progressing owner: host-crossing)` (probe `stall-5`, `🗑️generated/stall-5.txt`, `stall-err-5.txt`).

## Root cause

The message names `instance 0`. The failing check is `MountedOwnerTurnV1::admit` (`🔌️plugin/🏇️mounted-owner/🦀️.rs`): `instance_id == 0 || expected.instance_id != instance_id || expected.operation.0 == 0 || ...` returns `mounted turn has stale instance, operation or generation`. The identity it compares is built from the turn's own `cx` (`🧯️cleanup-pumps` line 173), so only the zero cases can fire. The mounted-owner JSON schema pins `instanceId` `minimum: 1` and the guest's own `NEXT_INSTANCE_ID` starts at 1.

The gateway opened the export guest as instance 0: `export_artifact_media_scoped` called `channel.export_media_scoped(0, ...)`; creation and read-back (`activate(0)`, `import_initial_artifact(0)`, `exchange_blocking(.., 0, ReadArtifact)`) did too, and the routing slots (`route_slot`) counted from 0 with `0` as the capability-less default in the action, commit and inference paths.

For a guest of cell id 0 every live cleanup turn runs the maintenance step (`mounted_owner_maintenance_step`), which is where the archive load ladder runs, through `admit`. The admit refuses, the cleanup job ends in a faulted outcome and the pump absorbs a single faulted outcome as a normal terminal. Only `RUNTIME_LIVE_PRIOR_OUTCOME_LIMIT` consecutive ones surface as `PriorOutcome`, which is poll 50. So:

- the archive unit never ran its first step: the `Pending 0/1` that earlier notes (`🔎️document-load-stall-2026-12-08.md`, `🔎️note-load-stall*.md`) tried to explain with the ladder, budgets and the 30 s no-progress ceiling;
- the constant per-turn cost in `s4`/`phase7` (about 17 000 drive steps and 110 M fuel per `Pending` turn, no growth) is the failing cleanup job being rebuilt, faulted and retired on every turn, not decode work. The 171 k step final turn is the surfaced fault's close path.

`artifact_create` survived because creation needs no maintenance pass; the Dec 6 runs that reached `Running 117/119` were action flows whose instance is a minted target id (`0x8000_0000 + n`), never 0.

## Fix (host side; no guest rebuild)

- `PluginArtifactChannel::FIRST_GUEST_INSTANCE = 1` and `guest_instance_refusal` (`🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🧩️instances/🦀️.rs`): `ensure_instance_with_source_scope` refuses instance 0 with a `channel.not-wired` fault before any guest is opened, so the mistake is loud instead of 48 silent turns.
- `FIRST_ROUTE_SLOT` (routing crate, `🔀️routing-and-shell-routed`): `route_slot` counts from it, `route_for_slot` subtracts it (slot 0 names no route). `action_instance_slot`, `commit_instance_slot` and `INFERENCE_ROUTED_INSTANCE` use it as default.
- Gateway callers (`🛂️gateway-backend/🧩️artifact-creation-and-routing`): create, import, read-back and `export_media_scoped` use `FIRST_GUEST_INSTANCE`. Shell-direct exchanges keep slot 0: the shell resolves its own instance id and never opens a guest.
- Long tests in `🏠️workspace/🧪️tests/🔬️long` use the constant instead of 0.

## Tests (language-agnostic fixture plus independent oracle)

- Fixture `🧩️instances/🧪️tests/🧫️guest-instance-ids.json`; test `guest_instances_start_at_the_mounted_owner_schema_minimum` reads the minimum from the mounted-owner JSON schema and checks `FIRST_GUEST_INSTANCE` and the refusals.
- Oracle `🧩️instances/🐍️guest-instance-oracle.py` (Python `json`, no shared code): 6 rows, 0 failed.
- Routing law added to `plugin-capability-routing` quick test: smallest slot is `FIRST_ROUTE_SLOT`, `route_for_slot(0)` is `None`.

## Verification

- `repo cargo --store=shared --configuration=prototype -- test -p semio-os-mcp-plugin-runtime --lib guest_instances_start`: 1 passed (`🗑️generated/inst-test-3.txt`). The routing quick-test addition and the long-test constant edits compiled as part of `repo run @semio-tech/framework-os-mcp-rs:build` (EXIT 0, `gw-build-2.txt`) but the quick/long suites themselves were not run.
- Gateway rebuilt (host-side fix only; the note component was not rebuilt).

## Probe results

- Note export (`stall-7.txt`, `stall-err-7.txt`): the stale-instance fault is gone and the load now advances (Pending 0/1 at poll 1, Running 48/49 at poll 7, 97/98 at 13, 117/118 at 19, 118/120 from poll 49). It still ends `BUDGET_EXCEEDED` (111 polls in 211 s, last status `Running 118/120`). Verdict: FAIL, but for a different, later cause.
- Per-turn cost: still about 128 M fuel per turn in `phase7` (= `Phase::Poll`, about 20 000 guest-advance steps). With instance 1 this is the guest's own poll work while the load ladder idles at 118/120, not the failing-cleanup rebuild. My hypothesis that fixing instance 0 would remove the cost was WRONG for the steady-state cost; it only removed the 48 silent `Pending 0/1` turns and the INTERNAL fault. Cutting it needs a guest-side profile (`SEMIO_GUEST_PROFILE`) of a turn at 118/120 and a note component rebuild (about 90 minutes); not done.
- gis create (`fast-6.txt`, row 4): still `BUDGET_EXCEEDED` after 346 s (about 5.6 G fuel). Not explained by this fix; no load trace covers that poll.

## Open

The remaining note stall (`Running 118/120`, constant 128 M fuel per Poll turn) matches the earlier 117/119 plateau in `🔎️document-load-stall-2026-12-08.md`; next step is the guest profile at that plateau.
