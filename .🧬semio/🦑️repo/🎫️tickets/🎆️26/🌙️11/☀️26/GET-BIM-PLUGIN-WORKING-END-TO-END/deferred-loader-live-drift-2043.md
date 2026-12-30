# Deferred loader reconciliation, 20:43

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`

Plan ag-deferred prior live SHA-256 `91c1ad4fd1f35258e9f562422d2c26c09d1dde468f62d6a772e451631de1a573`; current live SHA-256 `48818550dfb551364670b58942f0e748ee6b153f23db31efd3ccec14c23fbd02`; plan ag-deferred proposed SHA-256 `442035f480872892694cc2fc580c8e94c4c86649ec8caea8e46630139d470378`; current NEXT SHA-256 `dc7e26250497f43cd23e4d816126c9e82b9ad4b225fe38ccc1abdc5948f6b4d9`; new proposed SHA-256 `225be76e93c3fb036b7d5a54f813184e2fa49c330fdc83153370756082a86a6b`.

The current live loader still lacks the three reviewed file-specific notices. Apply only the three subject arguments below to the exact current live bytes; all other current owner changes are retained byte-for-byte. The existing terminal `!running.aborted && ownerCurrent()` guard and outer cancellation check are unchanged, as is the generic notice used by other controls. NEXT is an older different loader, not a replacement for current live. This is a proposed review diff, not a staged object; recheck current hash and the route-and-chrome dependency before applying and run managed loader checks. No parser or runtime test was run.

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
@@ -765,7 +765,7 @@
             const terminalFault = typedOperationFaultError(fault);
             const refusal = !running.aborted && ownerCurrent() ? programRefusalV1(terminalFault) : null;
             if (refusal !== null) {
-              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
               showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
               reportedTerminalFault = terminalFault;
             }
@@ -851,7 +851,7 @@
     if (withdraw.signal.aborted || !ownerCurrent() || error instanceof ImportPickUnconfirmedV1 || (reportedTerminalFault !== undefined && error === reportedTerminalFault)) return;
     const refusal = documentLoadCancelledV1(error, running) ? null : programRefusalV1(error);
     if (refusal !== null) {
-      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
       showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
       return;
     }
```
