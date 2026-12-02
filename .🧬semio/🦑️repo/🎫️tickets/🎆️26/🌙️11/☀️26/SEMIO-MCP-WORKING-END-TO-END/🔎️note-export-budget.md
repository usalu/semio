# 🔎️ Note `artifact_export` and the later `artifact_validate` fail with `BUDGET_EXCEEDED` (document load)

## Symptom

`artifact_export {artifactId}` of a fresh `s.note.note` answers `BUDGET_EXCEEDED: the document load did not settle its cancel within its wall budget` after 213 s. A second `artifact_validate` on the same note, after the flow had touched the artifact with an action, fails the same way after 214 s. `artifact_create` (10.7 s), `artifact_open` (0.6 s) and the first `artifact_validate` (14 s) are fast.

## What the message is

The only producer is `load_archive_carrier` (`🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/📂️documents-and-backbone/🦀️.rs`): the host drives the guest's stepped, ACK-owned whole-document archive load (`LoadDocumentArchive` admit, `PollDocumentArchiveLoad`\*, cancel, acknowledge, `store::DocumentArchiveLoadHost`). `DOCUMENT_LOAD_WALL_BUDGET` is 150 s; at the deadline the host sends `CancelDocumentArchiveLoad` and keeps polling; if the guest has not reached its terminal after `COMMAND_RESUME_WALL_BUDGET` (60 s) more, the instance is discarded and this fault is answered. So 150 + 60 + the last poll = 213 s. The wait is therefore already bounded and typed; what fails is that the guest load makes no terminal in 210 s.

## Two callers, one cause: a document load into a guest

| Step | Path | Load |
| --- | --- | --- |
| `artifact_export` | `export_artifact_media_scoped` opens a fresh private channel (guest open takes about 1.6 s), `export_media_scoped` -> `drive_export_media` -> `load_archive_carrier`, then `MediaOut` | the whole stored pair is loaded into the fresh guest |
| second `artifact_validate` | `validate_artifact` -> `read_artifact_bytes` -> `read_live_session_artifact_bytes`. After an `action_prepare` (even one refused by input validation) `select_target` registered a guest instance for the artifact, so `ActionAdapter::artifact_instance` answers `Some` and `read_session_artifact` sends `ReadArtifact` through `RoutingArtifactChannel::exchange`, which first seeds the session guest (`seed_session_guest` -> `load_session_document`, detached scope) | the same load, only to read back the pair the host already stores |
| first `artifact_validate` | no instance was selected yet, so the stored pair is read directly, then `codec_print_mirror` runs on a fresh guest | none, so 14 s |

## Reproduction and evidence (copied native binary, private folder, no other agent touched)

Probe `🐍️probe-export.py` (create note, export, `progressToken` set so the server's progress notifications are visible, `sample` of the server during the export):

- `exp-note-1`: create 11 to 15 s, export `BUDGET_EXCEEDED` after 214 to 220 s, five runs, identical.
- Not a lock, not a hung cancel: three `sample` profiles at 25, 50 and 75 s into the export show the load thread inside `exchange_sequenced` -> `poll_turn` -> `GuestPollSession::drive_step` -> `advance_native` -> interpreter `advance_scalar` / `burst::run` for the whole time (about 68 % of the samples in guest instructions, about 19 % in post-turn relay and history capture; the worker pool and the serving thread are parked). The guest is CPU-bound for the full 150 s.
- Not slow-but-progressing: the progress notifications of the export job are `resolving-component 0.0`, `opening-guest 0.625`, `loading-document 0.75`, and then nothing for the next 130 s. The job only reports a changed `(phase, fraction)`, and the fraction is the guest's `completed / total` of the load, so `completed / total` did not move at all while the guest burned CPU. A load of a 299 byte pack and 237 byte SPR decodes in the guest in a handful of units; a progressing load would have moved the fraction at the first decoded record.
- The host-driver policy is not the limit: `root.turnExecutionFuel` x50, `root.turnFuel` x16 with `maximumTurnMicroseconds` 20 s, and `admission` / `drive` / `wake` items x16 and copy bytes x64 (`🧪️host-driver-policy-export-A.json`, `-B.json`, `-C.json`, passed with `--host-driver-policy` through `POLICY=` of `🐍️probe-export.py`) all end the same way, with the same silent fraction.
- The guest's own stall ceiling (`DOCUMENT_ARCHIVE_WAIT_CEILING_US`, 120 s, `expire_stalled_document_archive_loads`) never fires, although the load stands still for longer than that. `observe_archive_wait` is only reached when a funded archive or replacement unit answers an empty progress; the `starved` branches of `maintenance_ladder_unit_step` (`available_items < DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS`, `plugin_grant_funds(demand, grant)` false after `covering_grant`) `continue` without observing the wait, so an unfunded load spins every turn without ever reaching the ceiling.

## Root cause as far as evidence goes

1. Everything that needs a guest to hold a document (export of any kind, a live read after an action target, every action on a bound artifact) runs the stepped load, and for this note the load makes no measurable progress in the guest while consuming all CPU. The guest turn loop is not blocked and no lock is held; the load is starved or unfunded inside the guest, and the starved paths do not reach the guest's own 120 s ceiling, so the first typed answer is the host's 210 s one.
2. Separately and certainly wrong: the live read of an artifact whose guest never loaded it forced a document load whose only purpose was to read back the pair the host stores.

## Changes

- `🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs`: `RoutingArtifactChannel::unloaded_read`. A folder workspace persists the guest's pair after every commit (`persist_folder_guest`), so a `ReadArtifact` of a guest that does not hold the session document is answered from the stored pair, before any channel is opened or document loaded. A guest that holds the document, a hub workspace and every other command still go through the guest.
- `🏠️workspace/📨️plugin-artifact-channel/📂️documents-and-backbone/🦀️.rs`: `PluginArtifactChannel::holds_session_document`, and `load_progress_note`: both budget faults of the load (`reached its wall budget` and `did not settle its cancel`) now name the polls made, the elapsed seconds and the last status (`Pending|Running|... completed/total`), so the next probe tells a spinning guest (many polls, constant status) from a slow one (few polls, moving status) from the fault message alone.

## Tests

- Language-agnostic vectors `🏠️workspace/🧪️tests/🧫️fixtures/folder-custody.json` (`unloadedReads`, five rows) with schema `🧬️schema/folder-custody.json`.
  - Bun, independent SQLite oracle (`🧪️tests/🟦️.ts`, "unloaded read vectors match an independent SQLite source decision"): `repo test-file` passed, 5 pass 0 fail (ran on g1-m13).
  - Rust replay `🧪️tests/🔬️quick/🧭️plugin-capability-routing/🦀️.rs` `a_read_of_a_guest_that_does_not_hold_the_document_answers_from_the_stored_pair`: written, not run (the `semio-os-mcp-workspace` test build needs the whole host graph and the host has no memory for it).

## Open

- Why the note guest's archive load does not advance (starved grant versus a stuck phase) needs the telemetry above or the guest's `document_load_diagnostic` (`maintenance-ladder`, only printed under `SEMIO_RUNTIME_DIAGNOSTICS` inside the guest, which the interpreter does not forward). Next probe: rebuild, run `🐍️probe-export.py`, read `polls` and `last status` in the fault.
- Likely lever once known: the starved branches of `maintenance_ladder_unit_step` must observe the archive wait (so the 120 s ceiling fires with the phase named) and the grant that funds the `DecodeParent` / `HydrateParent` demand of a note must be raised in `🏛️host-driver-policy.json` or `💡️host-operation-policy.json`, with a law test that funds the largest staged archive phase, the same way the open grant was fixed (`🔎️guest-wire-reserve-grant.md`).
