# Regressions at hub e0000 (transfer X5, viewer worldPick and V4)

## 1. Export Document refused with `framework.document-transfer.shell-owned`
- Cause: another worker's in-flight change to `ShellHost/shell-actions/input-funnel` moved the shell interception of export/import into the `commandAddress` branch, guarded by `declaredProgramCommandV1`. The process app declares `exportArtifactDocument` as an action (kind `shell`), so no address resolves, the shell skipped it and the program refused it. The refused turn then wedged every later input with the same stale error (`native-return-refused`), which explains the cascade in the transfer report.
- Fix (TS): new pure `shellPerformsDocumentTransferV1` in `ShellHost/program-invocation`; the funnel uses it, so an action-addressed export/import or a declared command is shell-performed. The Rust guard (`shell_owned_verb`) stays as the backstop.
- Native law: `agent-artifact-route/tests` "document transfer is shell-owned however it is addressed", 29 pass via `repo test-file`; `repo typecheck` passes for the touched files.

## 2. Viewer `worldPick` dropped with console.error
- Cause: the World3dHost empty-click gesture dispatches `worldPick` when no interaction domain is bound; the viewer declares no selection owner. The click now lands on the canvas because panel layout differed in e0000 (see V4). The drop is correct, the console.error is not.
- Fix (TS): the funnel keeps the ledger refusal but no longer logs a console fault for the host-owned gesture `worldPick` (`UNOWNED_WORLD_GESTURE_ACTION_IDS_V1`). The viewer stays selection-free, read-only.

## 3. V4 open-with sections `["ARTIFACT","—"]`
- Cause: screenshot e0000-viewer-step04 shows the shell layout mid-rework (Artifact panel clipped, Viewer/Workpiece tab strip missing). That is the INLINE-WORKBENCH-PANELS-INTO-NAVBAR-AND-FOOTER work, closed 00:15 after the e0000 build with the panel headers restored. No program or open-with code change. Not separately fixed.

## Verification status
- Unit law and typecheck passed.
- Browser rerun `V=rg` (transfer:9548): X0-X16 pass, including X5 Export Document (non-empty archive), Import Document and Load Model. Remaining 4 failures (Foversized/Fgarbage) are fixture problems: `x-transfer-oversized.step` and `x-transfer-garbage.step` no longer exist in `🗑️generated` (setFiles "Failed to add file"), unrelated to this regression; regenerate them to rerun.
- Viewer (9549) produced no report (no out file, status missing): the viewer fix (quiet worldPick) and V4 are not verified in the browser. Rerun `V=rg PAIRS="viewer:9549" ./run-actions.sh`.
- No Rust change; no rebuild request.

## Changed files
- ShellHost/📨️program-invocation/🟦️.ts
- ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts
- ShellHost/🌉️agent-artifact-route/🧪️tests/🟦️.test.ts
