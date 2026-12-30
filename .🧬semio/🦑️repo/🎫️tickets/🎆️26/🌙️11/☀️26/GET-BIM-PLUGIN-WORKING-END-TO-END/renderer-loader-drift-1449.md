# Renderer loader drift, 14:49

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`

Plan z prior live SHA-256 `6016f858de0705602f872e44d61d6bfc0fdb175f7766bd35f1d1a331f0a9f939`; current live SHA-256 `91c1ad4fd1f35258e9f562422d2c26c09d1dde468f62d6a772e451631de1a573`; plan z proposed SHA-256 `089f2eee7fa4055f4118d86432170aaf39079337e20394797f92b33c8a1e5e9b`; current NEXT SHA-256 `dc7e26250497f43cd23e4d816126c9e82b9ad4b225fe38ccc1abdc5948f6b4d9`; new proposed SHA-256 `9cbbd41c78927f92a7aebe4d8bb922269a5788e379c282ab6d297f2d511b6b45`.

Neither file-subject fourth argument has landed in current live. Retain the path and rebase its two exact additions onto current live. Live additionally introduces an inline terminal-fault notice and suppresses the outer catch for that same fault. This exact two-call rebase leaves the new inline notice unchanged; therefore it does not establish file-specific wording for that newly introduced path. All live bytes outside the two calls are preserved and that semantic gap needs owner review. Preserve all live changes; taking the stale z object would undo them. No live source or plan was changed. Recheck the live hash before applying.

The new inline notice at live line 766 belongs to the direct actor's file-import dispatch. `applyRequestFileOpenEffect` calls `importRequestedFilesV1` (lines 346–372); its `dispatchOne` (lines 712–774) is passed to `importOpenedFilesV1` at line 822. That helper sends the opened files through the callback (`🛠️ShellHelpers/🎞️media-import/🟦️.ts:159-175`), and the terminal observer uses `importChunkCompletesFileV1` (lines 82–86). The sole non-file fallback through that callback is `importAbort` when the signal is already aborted (lines 181–185); the inline notice is gated on `!running.aborted` (loader line 764). Pick finish/abort otherwise use the separate control callback. A follow-up should also add the file subject to this inline notice so its handled terminal fault retains the intended file wording. Verify with a file terminal-fault fixture, a generic non-file refusal, and aborted-control negative; this is source reasoning, not a browser result. The patch below deliberately remains the requested exact original two-call rebase.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
@@ -479,7 +479,7 @@
     try {
     await sendNaturalFilesToActionV1({
       spec: fileAction, actionId: importAction || "importSnapshot", args: encodePackValue(args ?? {}), namedArgs: (fileName) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), fileName, language: currentShellLocaleV1() }), batchArgs: (files) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), files }), instanceId: baseSession.instanceId,
-      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
+      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current, "file"), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
       notify: (notice, name, options) => transfers.notifyDocumentTransfer(notice, name, notice === "import-cancelled" ? "info" : "error", options),
       track: (name) => transfers.trackDocumentTransfer(name, baseSession.pluginId),
       current: () => isCurrentEffectOwner(effectOwner) && (actor === null
@@ -849,7 +849,7 @@
     if (withdraw.signal.aborted || !ownerCurrent() || error instanceof ImportPickUnconfirmedV1 || (reportedTerminalFault !== undefined && error === reportedTerminalFault)) return;
     const refusal = documentLoadCancelledV1(error, running) ? null : programRefusalV1(error);
     if (refusal !== null) {
-      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
       showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
       return;
     }
```
