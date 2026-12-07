# Chunked redo history: probe read the history mid-reprojection

## Evidence
Chunked redo completed (operation 384) with history `cursor 7, canUndo false, reprojection {kind step, done 1, total 1, paused false}`; addNode still `applied=false`, no `redo` row. Inline redo reports `cursor 8, canUndo true`, a `redo` upsert, addNode `applied=true`, no `reprojection` field.

## Decision
The history snapshot carries deferred-reprojection progress by design (store `pending_reprojection`, stepped per poll). A snapshot with `reprojection` is an explicitly unsettled projection, so operation completion is not the settled history. The probe read it right after completion: probe defect (b).

## Fix
`guest-editor-probe.ts` history roundtrip: after completion, while the snapshot has `reprojection`, drive further polls (spawned jobs if any, else empty poll) and re-read, bounded by `law.execution.maximumTurns`; then assert `reprojection` is gone. The `history` return type gained `reprojection`. No guest change, no native test. Verify with a probe rerun on a rebuilt bundle (not run).

## Risk
If empty polls do not advance the step, the new assertion `redo history reprojection settled` fails, which would indicate a guest stepping bug.
