# 📥️ Refreshed document-load reconciliation

Current live SHA-256 `ee93b9ec054144737202927c27252643e844be5cd9a5f6ec63028d9e1843819e`; proposed SHA-256 `512f97172e16dd2199ed44535d6ea6fd283a94b233872bad643469211d1fec0c`; reviewed overlay SHA-256 `8323b29e4bda6e1312f0d57331b21ae33f15fc010e259984ab96bdfffb06ca13`; current NEXT SHA-256 `dc7e26250497f43cd23e4d816126c9e82b9ad4b225fe38ccc1abdc5948f6b4d9`.

Both exact contextual hunks of [the prior review](document-load-live-drift-1259.md) still apply uniquely. The proof compares the complete live source to the proposal and finds only the same two fourth-argument additions. The surrounding live file is preserved. The paired route-and-chrome fourth-argument declaration remains required.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
@@ -446,7 +446,7 @@
     try {
     await sendNaturalFilesToActionV1({
       spec: fileAction, actionId: importAction || "importSnapshot", args: encodePackValue(args ?? {}), namedArgs: (fileName) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), fileName, language: currentShellLocaleV1() }), batchArgs: (files) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), files }), instanceId: baseSession.instanceId,
-      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
+      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current, "file"), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
       notify: (notice, name, options) => transfers.notifyDocumentTransfer(notice, name, notice === "import-cancelled" ? "info" : "error", options),
       track: (name) => transfers.trackDocumentTransfer(name, baseSession.pluginId),
       current: () => isCurrentEffectOwner(effectOwner) && (actor === null
@@ -748,7 +748,7 @@
     if (withdraw.signal.aborted) return;
     const refusal = documentLoadCancelledV1(error, running) ? null : programRefusalV1(error);
     if (refusal !== null) {
-      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
       showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
       return;
     }
```
