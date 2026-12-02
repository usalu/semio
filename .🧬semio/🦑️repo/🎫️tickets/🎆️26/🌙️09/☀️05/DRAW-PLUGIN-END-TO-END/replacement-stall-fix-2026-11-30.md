# Replacement stall and envelope Fault without cause, 2026-11-30 (source-only, no cargo/build)

## Browser reproduction (live :55644, diagnostics on via localStorage SEMIO_RUNTIME_DIAGNOSTICS=1)
- Probe: T/probe-replacement-stall-30.mjs (importSvg with diagnostics; worker console to a log). Run it with `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- ...` (plain `repo tools exec --light` without the capacity wrapper, or a headless Chromium under memory pressure, killed the browser (GPU process exit_code=15) within ~2-20 s of loading Draw; plain `bun` also died when the host was loaded).
- Result: status bar "Document load: Loading document: 131 of 139" stuck for 70 s+ (earlier build 1147 of 1150).
- Reading the counter (`document_archive_load_completed`, archive-load module): total = members+1 + fold + `STORE_REPLACEMENT_STAGES`(8) + 2*members + decoded; completed adds `active.stage = replacement.state.stage()`. Missing 8 = the replacement is still at stage 0 = `Initializing` (the missing 3 of 1150 earlier = stage 5, CandidateReady, in that run). So the second load's store replacement never leaves Initializing/early states; archive load sits in AwaitingMembers/AwaitReplacement.
- During the stall: `typed-operation silent` lines carry `gate=none`; the cancelled setCamera (op 704) shows Worker `s=false rej=true/true` (birth admission pending) then Retiring `term=true`; return-escrow table states `[2,2,2,0,0,2,0,2,...] free 27 claims 5`, later `[3,0,0,2,..] acknowledged 0b0 free 30`, `core_wire true renewable false`; ~6400 `typed-operation slots` lines/s; maintenance stage 15 (mounted job maintenance/close, 2-3 ms per run) repeats while stages 14/23/24 are rarely seen. No document-load diagnostic text exists in production (`document_load_diagnostic` is only a trait method; no caller prints it), so the exact stuck owner is still not named by the live page. Candidate list of blank-switch-fix-2026-11-30.md stands (worker retirement slots / escrow rows / ladder starvation by stage 15).
- Not proven: the exact stuck step. Needed next: a call site that prints `document_load_diagnostic` for a stalled load (see "Next" below).

## Native finding (coordinator message): envelope Fault with `refusal: None` (laws in envelope-laws)
Root cause of the missing cause (proven by reading):
- `drive_envelope_decode_jobs` (maintenance ladder `envelope-ladder`) REMOVES a decode job from `envelope_decode_jobs` as soon as it is terminal-empty, including a job that ended in `ClosingFault`/`Complete`.
- `advance_artifact_envelope_load` then finds no replacement, no decode job, no ingress and returns the final `Fault`; `artifact_store_replacement_refusal` looked only in the (gone) replacement and decode registries, so it printed `None` although the decode job had recorded `WorkerFault`.
- The worker fault detail was also reduced to its byte length.

Fix (production):
- `🗃️document/📨️envelope-decode-and-ingress`: `ArtifactEnvelopeDecodeRefusal::WorkerFault` now carries the first detail page (`ArtifactStoreRefusalCode`, 96 bytes, same as the initializer) and `into_fault` prints it; the type is re-exported from `🗃️document/🦀️.rs`.
- `🧵️instance/📄️docs/📥️staging/🧱️components`: `EnvelopeJobs.envelope_decode_refusals` (4 slots, Copy, keyed by operation and generation) with `note_envelope_decode_refusal` / `envelope_decode_refusal`.
- `🪜️maintenance-ladder/📥️staging/🗝️envelope-ladder`: before removing a terminal decode job its refusal is kept.
- `🧵️instance/📄️docs/📥️staging/🚪️ingress`: `artifact_store_replacement_refusal` now answers, in order: replacement refusal; live decode refusal; kept retired decode refusal; synthetic `artifact-store.replacement-uncommitted` for a Complete uncommitted replacement without refusal; synthetic `artifact-envelope.load-owner-absent` for a handle with no owner. It can no longer return `None` for a Fault poll.

Expected after the coordinator's rerun: the three envelope laws still fail until the underlying cause is fixed, but `[TRACE] Drawing live envelope load faulted: Some(Fault{ artifact-envelope.decode-worker-fault ... : <worker detail slug> })` (or one of the two synthetic codes) names the faulting step. Hypothesis: edit-bearing envelopes fault in the decode worker's history-edit decode (`📡️spr/📜️history/🛬️decode/🧵️edit`), not in replacement; the detail slug will confirm.

## Files changed
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/📨️envelope-decode-and-ingress/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/🧱️components/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🗝️envelope-ladder/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/🚪️ingress/🦀️.rs
- T/probe-replacement-stall-30.mjs (new)

## Run
`cargo test -p semio-s-artifact-draw-drawing-editor-tests-2 envelope_laws`, then `-p semio-plugin-tests-...` envelope-decode-ladder laws (`advance_artifact_envelope_load_reports_a_live_decode_as_pending_not_fault`). Compile risks: `detail.page(0)` return type (same call as the initializer), `ArtifactStoreRefusalCode` visibility in the re-exported pub enum.

## Next (browser stall)
Add a rate-limited `eprintln!` of `document_load_diagnostic(grant)` from the ladder when `archive_wait` observes > 10 s (maintenance-ladder unit step, `archive_waited` branch) so the live page names the replacement state/worker/demand; one rerun of the probe then closes the stall.
Confidence: envelope-cause finding high; browser root cause not found (low).

## Follow-up: ladder scheduling (2026-11-30, source-only)
Scheduler rule read from `🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs` (`maintenance_ladder_unit_step`): positions 0..13 are fixed pressure units, then `MAINTENANCE_STAGES` rotation positions starting at `maintenance_stage` (cursor); the cursor becomes `stage+1` when a stage runs; the FIRST unit returning non-empty progress ends the call, and the outer loop repeats until the loan or deadline is spent. This IS round robin: after stage 15 progresses the cursor is 16, so stages 24, 14 (and 23) are visited before 15 again. The "stage=15" trace is only the last stage run (traced when the whole call takes >= 2 ms), so the starvation hypothesis is NOT supported; stages 14/24 are visited but report empty progress (they wait).

Real defect found in the same function: when stage 14/24 reports a funded wait (`archive_waited = true`) and a LATER stage (stage 15, busy mounted job closing under `document_blocks_pending_effects`) returns progress, the function returned early: (a) `archive_wait.clear()` ran on every such turn and (b) the end-of-function `archive_wait.observe` never ran. So the 120 s `DOCUMENT_ARCHIVE_WAIT_CEILING_US` fault could never fire while any other stage progressed, exactly the live stall (endless, no fault). Possible circularity (stage 15 closing a mounted job whose worker retirement needs stage 23) is not excluded but not provable without the new diagnostic.

Fix: `archive_wait_effect` (pure): only progress of unit 14/24 clears the witness; progress of another unit observes the wait when this call already saw 14/24 wait; else keeps it. New `observe_archive_wait` (used by both exits) counts the wait, prints `[TRACE] document load stalled <us>us: <document_load_diagnostic>` once per ten seconds when runtime diagnostics are on, and expires the load with the named `plugin.document-load.failed` fault at the 120 s ceiling.
Native law: `archive_wait_effect_laws::a_busy_unrelated_stage_never_resets_a_waiting_archive_but_its_own_progress_does` (pure decision; a full busy-mounted-job + pending-replacement fixture was not written without a compiler). Run: `cargo test -p <instance package of 🧵️instance/📦️packages> archive_wait_effect_laws`.
Expected live effect after rebuild: the Import SVG stall now logs the stuck replacement/archive state (`replacement op=.. state=.. worker=..`) after 10 s and faults with the phase after 120 s instead of hanging; it does not by itself make the load finish. Live probe not rerun (needs rebuild).
File: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs
