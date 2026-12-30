# Kept-file cancellation signal — 20:48

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`

Current live SHA-256 `2ba18580b40e4a9e42a376422557d1f4f574f09b31a41d11ea7f69ebed222870`; standalone proposed SHA-256 `1a62bc69f89097c6058cd3c3498fa1ae90ac5efdeafa33143cccfe8cf2fdd958`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx
@@ -899,7 +899,7 @@
   /** 📂️ Reopens the kept archive and exact selected surface under its persisted document identity. */
   const openKeptFile = async (document: LocalDocument, signal: AbortSignal, show = true): Promise<boolean> => {
     if (folderStoreRefusedV1(documentLibraryModeV1(core.localDataDir), "openKeptFile")) return false;
-    if (signal.aborted || !(await supersedeGateV1(core.sessionRef).allow()) || signal.aborted) return false;
+    if (signal.aborted || !(await supersedeGateV1(core.sessionRef).allow(signal)) || signal.aborted) return false;
     if (!beginDocumentTransferV1(transferInFlightRef)) {
       notifyDocumentTransfer("transfer-busy", document.name, "info");
       return false;
```

This is the single caller edit against the current live scope, not the combined deferred renderer proposal. The existing browser actions queue aborts the prior controller when a new document action arrives (`🏛️ShellHost/🗃️browser-documents/production-actions.ts:32–42`), passes the signal to the open port (`:51–54`), and ShellHost forwards it to `openKeptFile` (`🏛️ShellHost/🟦️.tsx:319–325`). The function already refuses an aborted signal before and after the gate, wires the same signal to the transfer task at lines 907–910 and retains its exact owner checks at 916–925. This changes neither task ownership nor custody checks. In library mode this old folder-store path refuses before the gate.

Actual scope `openKeptFile` was extracted with the TypeScript parser and executed with the ticket candidate supersede helper. The tests failed first `20261229T204833202Z-73783-bz4w7o`; after the single edit they passed two cases/five assertions `20261229T204842948Z-74199-flmh36`: pending capture cancellation promptly settles and an abort concurrent with permission still refuses before transfer begins. This is a light synthetic port test, not a mounted browser or full TS typecheck.

Coordinate with the current transfer-scope merge owner: apply this exact one-call intent to the already reviewed combined transfer object and recheck its complete hash; do not treat this standalone after hash as that combined object. No live source, stage, running queue, browser, Pages, Git state or build was changed.
