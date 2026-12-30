# Deferred renderer file-refusal wording

Reviewed live loader SHA-256 `91c1ad4fd1f35258e9f562422d2c26c09d1dde468f62d6a772e451631de1a573`. Proposed local file SHA-256 `442035f480872892694cc2fc580c8e94c4c86649ec8caea8e46630139d470378`. The loader stage depends on the stable batch landing `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx` at SHA-256 `6c2286007194e44e3cfdb3dcb48b2f5d9498ad1dd3c09233eea75da2350b653b` or a newly reviewed equivalent that supports the same optional file subject.

Retain the original direct transfer and outer file-refusal changes. The newer terminal refusal comes from the file-import dispatch and only reports while the running signal is live and the same owner remains current. The control-abort path cannot emit that notice after cancellation.

The shared dispatch helper also serves non-file pick controls and retains its generic call. Before landing, recheck all current source witnesses and run the managed loader checks. This is a local patch review and executes no renderer, build or Pages write.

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
@@ -763,7 +763,7 @@
             const terminalFault = typedOperationFaultError(fault);
             const refusal = !running.aborted && ownerCurrent() ? programRefusalV1(terminalFault) : null;
             if (refusal !== null) {
-              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
               showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
               reportedTerminalFault = terminalFault;
             }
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
