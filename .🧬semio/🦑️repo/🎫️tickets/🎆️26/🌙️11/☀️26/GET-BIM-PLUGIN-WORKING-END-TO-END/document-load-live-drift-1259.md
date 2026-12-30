# 📥️ Document load live drift, 29 December

Read-only proposed rebase of the previous fifth live drift patch. Current live SHA-256 `a2a30e455f6c9fc3f75045410ba6e8d7c2da4dcc28a9403f11cc472392918761`; proposed SHA-256 `5351274fceabd9e31904fb5503a6fa76bd1443cceafc702614f265392f718441`; reviewed overlay SHA-256 `8323b29e4bda6e1312f0d57331b21ae33f15fc010e259984ab96bdfffb06ca13`; current NEXT SHA-256 `dc7e26250497f43cd23e4d816126c9e82b9ad4b225fe38ccc1abdc5948f6b4d9`. Previous reviewed live base was `f563115a7b4c25a912619291cdd4c0bc5be4a7fc99800e187c9b1f84591727f7`. Both prior patch anchors still occur exactly once. Preserve all current live changes, including `trackFileIntakeV1`, catalog ownership/cleanup and newer WebP preview and cancellation behavior; do not copy overlay or NEXT wholesale.

The two file-subject arguments require the carried `settledFaultNoticeV1` signature that accepts the fourth argument; verify that dependency is included and test file refusal and catalog flows. This is a two-way proposed patch, not a reconstruction of prior base bytes. Recheck full hashes before staging.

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
