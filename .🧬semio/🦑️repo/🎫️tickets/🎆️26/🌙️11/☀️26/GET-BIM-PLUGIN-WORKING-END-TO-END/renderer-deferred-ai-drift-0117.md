# Deferred ai loader continuation — 01:17 UTC

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`

Plan ai-deferred prior live SHA-256 `241327de5e8d90d1d69a2ab6e36d7680bb1547ab4cddf981ba28d8f301f645f4`; current live SHA-256 `eecac6e62a2ecf70b3b28644725b01f48df1f2c52325c7bda350ac5e5b01b32a`; plan ai-deferred proposed SHA-256 `9ec80e74223439a8b3c69f3c9f2f6c3a796b767de68be77e6dcbfcb658ec42d5`; current NEXT SHA-256 `dc7e26250497f43cd23e4d816126c9e82b9ad4b225fe38ccc1abdc5948f6b4d9`; new proposed SHA-256 `e4e50e105bac22e2d42865998cff233e1faf90b2c173d32a75c548cd6d34941b`.

The prior live bytes were recovered from the held `pool-0` and hashed. The live-only change captures `selected` as `pictureFiles` before the async limit loop and uses that stable local for iteration and scaled-file replacement; it is retained byte-for-byte. The three previously reviewed file-subject notice calls are the only proposed edits.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
@@ -480,7 +480,7 @@
     try {
     await sendNaturalFilesToActionV1({
       spec: fileAction, actionId: importAction || "importSnapshot", args: encodePackValue(args ?? {}), namedArgs: (fileName) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), fileName, language: currentShellLocaleV1() }), batchArgs: (files) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), files }), instanceId: baseSession.instanceId,
-      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
+      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current, "file"), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
       notify: (notice, name, options) => transfers.notifyDocumentTransfer(notice, name, notice === "import-cancelled" ? "info" : "error", options),
       track: (name) => transfers.trackDocumentTransfer(name, baseSession.pluginId),
       current: () => isCurrentEffectOwner(effectOwner) && (actor === null
@@ -775,7 +775,7 @@
             const terminalFault = typedOperationFaultError(fault);
             const refusal = !running.aborted && ownerCurrent() ? programRefusalV1(terminalFault) : null;
             if (refusal !== null) {
-              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
               showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
               reportedTerminalFault = terminalFault;
             }
@@ -861,7 +861,7 @@
     if (withdraw.signal.aborted || !ownerCurrent() || error instanceof ImportPickUnconfirmedV1 || (reportedTerminalFault !== undefined && error === reportedTerminalFault)) return;
     const refusal = documentLoadCancelledV1(error, running) ? null : programRefusalV1(error);
     if (refusal !== null) {
-      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
       showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
       return;
     }
```

All three exact anchors occurred once in their respective positions; all other current bytes are preserved. Recheck live base and dependencies before use. This is not a typecheck or runtime test. No product, stage, plan or process was changed by this review.
