# Demo -> Blank in the browser on the matching core, 2026-11-29

Served `http://127.0.0.1:60231/` (serve pid 65331), core `12f5daa9d72560adbd4159a9033f0aefc65e001a72c15c725d9a7d7f8ee52d23`, `🔣️.json` `7e5bd795ba759d6497e56e2f92cb7e8846b5711aa4613c3328c0d99f6c9502f0`, both equal to the staged files. The earlier matrix on 61586 (old core) is NOT EVIDENCE.

## Result
One cell (en, all panels): STALL, also with the first error ignored and a 120 s poll: `Expected 0 layers, last read 1`. The switch never completes. The `setCamera #12 refused ... interactive-job.undecodable-fault` line is a separate cosmetic defect (below), not the cause: the stall persists with the warning ignored.

## The undecodable page (verbatim)
`[JSONFAIL] len=58 text="typed-operation cancelled before its next publication unit"` (probe hook on `JSON.parse`, `m-cell-1.log`). Source: `PublicationRawReason::Cancelled` writes literal prose bytes (`🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs:103`), planned by `reserve_cancelled_result` (line 67) on the Fault lane (`cancellation_result_lane(user_requested=false,..)` = Fault, `⏳️operation-progress/🦀️.rs:4-10`); the TS `typedOperationFaultError` (`📬️typed-result/🟦️.ts:56-61`) requires canonical Fault JSON, so the page becomes `interactive-job.undecodable-fault`. `from_payload` is not involved (its only caller, `👷️job/🦀️.rs:814`, is the preview path). Same defect for `PublicationRawReason::AdmissionCancelled` (`🖱️inline-interaction-and-latest-wins/🦀️.rs:170`, Fault lane, prose). `Complete` is on the Terminal lane (not decoded as a fault) and `Empty`/`Fault` are fine (`Fault` carries the canonical bounded bytes). Prepared, not applied: `cancelled-fault-canonical.patch` (both cancelled reasons become a canonical `interactive-job.cancelled` Fault via `ArtifactBoundedToolFault::from_fault`; law `cancelled_result_pages_are_canonical_bounded_faults`; NOT compiled, `TYPED_OPERATION_FAULT_BYTES` visibility and the exact JSON shape are assumptions).

## What the guest shows (guest diagnostics on: `localStorage SEMIO_RUNTIME_DIAGNOSTICS=1`, worker console, `m-cell-base.log`)
`[TRACE] typed-operation silent` lines (op, verb, stage, flags) after the switch click, sampled over time:

| t (s, relative ms-ticks) | op | verb | stage | session_rejected / admission pending | term |
|---|---|---|---|---|---|
| 770454 | 64 | setActiveExample | Worker | true / true | false |
| 777306 | 256 | setCamera | Worker | false (session admitted) | false |
| 787499 | 768 | setActiveExample | Worker | session admitted | false |
| 794544 .. 796723 | 896 | setCamera | Worker | true / true (units 512 .. 8192 silent turns) | false |
| 800684 .. 823075 | 896 | setCamera | Retiring | false | true |

- The setActiveExample typed operation (the switch itself) reaches stage `Worker` with its worker session refused and admission pending (`rej=true/true`): a refused-session admission that has not been re-admitted. Later operations (setCamera gestures, a TS re-dispatch of setActiveExample, op 768) go through the same state; each stays silent for thousands of units until it is cancelled (`term=true`, stage `Retiring`) about 25 s later, which is where the prose cancel page comes from.
- The actor never idles: `reactor more-work streak=12708 seen=15498 sources=["typed_operation","document_load"]` (the archive load is still pending); nine mounted slots are live (`drawing-composite` plus 8 panels/sections, each `--R:ackN/revN`).
- Boot-time typed operations completed (`typed-operation slots live=1/64 -> 0/64`); during the switch `live=2/64 peak=2`.
- Not printed by the existing diagnostics (no rebuild allowed): the archive-load status (stage, done/total), the replacement stage, the host's outstanding snapshot read leases, and pending page ACKs. The `archive/replacement wait` guest print no longer exists in the tree, so those fields could not be sampled every 5 s.

## Variations
- Panels closed (`PANELS=none`): the cell failed earlier on a probe wait (15 s locator timeout, a probe limitation, not the app), but the guest trace is the same: `setCamera` ops 192/384 in `Worker`, `rej=true/true`, silent for 128 .. 32768 units, then `Retiring term=true`. So the artifact panel and the other panels are not required for the stall.
- Not run: hidden artifact panel only, no prior interaction, setCamera suppressed, a second switch after 120 s (each needs a probe or app switch I could not add without a rebuild; the camera input is issued by the engagement/gesture layer itself).

## Native versus browser
Absent from `demo_then_blank_example_load_settles_two_consecutive_replacements`: (1) the host's snapshot read leases (canvas scene, panels, thumbnail) and the host-side page ACK order over jco; (2) nine live mounted window/panel slots; (3) concurrent typed operations (TS re-dispatches setActiveExample; a stream of setCamera inputs) against the same reserved worker-session source, so the first refused admission competes with others; (4) Core-wire row acknowledgement, the real clock and turn identity. The native law runs one replacement at a time on a local harness.

## Which old cause it matches
Worker admission: the typed operations' worker sessions sit `session_rejected` with admission pending and do not progress, and everything queued behind them (including the replacement's own sessions, which use the same `RefusedWorkerSource::admit_pending`) waits. It does NOT show the displaced-store reader lease (no `RetiringCommittedStore` evidence could be printed; the typed-op ladder stalls before that) and it is NOT a "never requested" case (setActiveExample reaches stage `Worker`). This agrees with the tools agent's observation: a host-held IDLE session (op 1345 kept its session open and idle while its successor overtook it) keeps the process-wide slot, and later admissions only proceed as earlier sessions retire; here op 64's refused session never gets re-admitted. The root cause inside `admit_pending` is still unlocated: no diagnostics reach that function any more.

## Next minimal step (needs one rebuild)
One print, tag-based, in `RefusedWorkerSource::admit_pending` only: which branch returned (`pp:gate|bind|cancel_alias|params`, `ap:advance`, plus `stage`, `authority.is_some()`, `admission.ready()` of the mounted admission) once per 64 silent turns for the typed-operation route (`plugin_framework_reserved_route`), then remove it with `remove-zero-diagnostics.patch`.
