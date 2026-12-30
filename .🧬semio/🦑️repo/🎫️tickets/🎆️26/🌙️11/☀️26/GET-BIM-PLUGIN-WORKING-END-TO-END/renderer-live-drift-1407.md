# Renderer drift review, plan u

Live content is preserved except for the exact prior reviewed BIM additions. Recheck all live hashes before use.

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`

Prior live SHA-256 `be518a91124342a153e94a266d3509560ed2222c564ed13c39f627b052d4d110`; current live SHA-256 `45173e6d74898ca659fd11aacd0f394b5c87a71cf9ee33ee51a2b34e1190ca4e`; reviewed overlay SHA-256 `8323b29e4bda6e1312f0d57331b21ae33f15fc010e259984ab96bdfffb06ca13`; current NEXT SHA-256 `dc7e26250497f43cd23e4d816126c9e82b9ad4b225fe38ccc1abdc5948f6b4d9`; proposed SHA-256 `a390b0d6f18439037d024e156a526d70c09a0871da522f6d135ec3b8bb510388`.

Plan u carried object SHA-256 `1297c05e7c4ffbacdc43bf89bab45490005fc78ba48974f03dc0880d5f8c1635`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
@@ -447,7 +447,7 @@
     try {
     await sendNaturalFilesToActionV1({
       spec: fileAction, actionId: importAction || "importSnapshot", args: encodePackValue(args ?? {}), namedArgs: (fileName) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), fileName, language: currentShellLocaleV1() }), batchArgs: (files) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), files }), instanceId: baseSession.instanceId,
-      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
+      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current, "file"), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
       notify: (notice, name, options) => transfers.notifyDocumentTransfer(notice, name, notice === "import-cancelled" ? "info" : "error", options),
       track: (name) => transfers.trackDocumentTransfer(name, baseSession.pluginId),
       current: () => isCurrentEffectOwner(effectOwner) && (actor === null
@@ -754,7 +754,7 @@
     if (withdraw.signal.aborted || !ownerCurrent()) return;
     const refusal = documentLoadCancelledV1(error, running) ? null : programRefusalV1(error);
     if (refusal !== null) {
-      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
       showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
       return;
     }
```

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts`

Prior live SHA-256 `4080f6dbe58e7f11beed2ce89e99c83c456cd04cf9a03222ff731afa835fe1bf`; current live SHA-256 `44a962604845aaabc640d90e5d77e18988f309cabed783374e8c338e788d3b03`; reviewed overlay SHA-256 `0ff0b9898f5cc7f070a6a31c036b0eb8e46cc27d505a888c9bbd72618820f5af`; current NEXT SHA-256 `8e8e1f348a2627d37256ebe42fdb540035d0c1caf562557201b6f7059def910b`; proposed SHA-256 `5f75ed488051736ed081bc4c1510fdc5bd3c8ad7c1d7423f0e66b01da5829f47`.

Plan u carried object SHA-256 `3f60ec080f3460376905b6bb1a1023a91de20b50479455346eac458b0d3cb783`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts
@@ -127,6 +127,44 @@
  * while a dispatch is in flight must see the bump, or it would hold an answer taken before it. */
 export function noteGuestIngressV1(instanceId: number): void {
   guestIngressGenerationByInstance.set(instanceId, guestIngressGenerationV1(instanceId) + 1);
+}
+
+const documentGenerationByInstance = new Map<number, number>();
+
+/** 🔁️ How many times the document of this instance was replaced (an import, a new or opened document, a restore): what a surface holds under another number belongs to another document. */
+export function documentGenerationV1(instanceId: number): number {
+  return documentGenerationByInstance.get(instanceId) ?? 0;
+}
+
+const documentReplacedListeners = new Set<(instanceId: number) => void>();
+
+/** 📣️ Calls `listener` the moment an instance's document was replaced, before any refresh of it ran; returns the way to stop. */
+export function onDocumentReplacedV1(listener: (instanceId: number) => void): () => void {
+  documentReplacedListeners.add(listener);
+  return () => void documentReplacedListeners.delete(listener);
+}
+
+/** 📦️ Runs a load that replaces the instance's document. A successful one counts as guest ingress, so no refresh pass that crossed before it answers a later request, it opens the next document generation and tells {@link onDocumentReplacedV1}. */
+export async function documentReplacingLoadV1<T>(instanceId: number, load: () => Promise<T>): Promise<T> {
+  const loaded = await load();
+  documentGenerationByInstance.set(instanceId, documentGenerationV1(instanceId) + 1);
+  noteGuestIngressV1(instanceId);
+  for (const listener of documentReplacedListeners) listener(instanceId);
+  return loaded;
+}
+
+const replacedSessions = new Set<string>();
+const sessionKey = (session: Readonly<{ pluginId: string; instanceId: number }>): string => `${session.pluginId}:${session.instanceId}`;
+
+/** 🪪️ Notes that the shell's primary program changed: `previous` is replaced until it is published again. */
+export function noteSessionPublishedV1(previous: Readonly<{ pluginId: string; instanceId: number }> | null | undefined, next: Readonly<{ pluginId: string; instanceId: number }>): void {
+  if (previous && sessionKey(previous) !== sessionKey(next)) replacedSessions.add(sessionKey(previous));
+  replacedSessions.delete(sessionKey(next));
+}
+
+/** 🪦️ Whether another program took this one's place: nothing owed to it may run, and nothing it answers may be shown. */
+export function sessionReplacedV1(session: Readonly<{ pluginId: string; instanceId: number }>): boolean {
+  return replacedSessions.has(sessionKey(session));
 }
 
 /** 📋️ Restores the clipboard fragment's exact byte integers when it crosses from JSON into Pack. */
```

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts`

Prior live SHA-256 `7639b7a4b75bf24e16088decc3d83b3a0fc78d463ef2da35248d300dfe5acb64`; current live SHA-256 `545b6cc527c5162bd1a82c0559c6e10fe18807dce50dbd75288c816744e5fabe`; reviewed overlay SHA-256 `7b18f1d4f32bd5004e72e8c520423f4fd8e6f0d3305648aa498a04b52391dc7f`; current NEXT SHA-256 `28f359a9fafcd13a77b1ca442216a3a7922b2989c6800c45c671e957ddea669f`; proposed SHA-256 `b1f0b6652c96c236af20591cad06683b8efeee767d98466d225cffd488c71f59`.

Plan u carried object SHA-256 `ad6da1b0c309907a697ec8cfc08b5be22c9c3aad306622929d57ba28ecfeebd4`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts
@@ -39,7 +39,7 @@
   markPluginInstanceRetiredV1,
   pluginInstanceWasRetiredV1
 } from "../🪦️instance-retirement/🟦️.ts";
-import { noteGuestIngressV1, performContextMenu, performInvocation } from "../📥️invocation-frames/🟦️.ts";
+import { noteGuestIngressV1, performContextMenu, performInvocation, documentReplacingLoadV1 } from "../📥️invocation-frames/🟦️.ts";
 
 //#region 🔖️plugin-runtime
 //#region 🔖️ChannelAdapter
@@ -234,7 +234,7 @@
     ...mediaTransportPort(requireChannel),
     readAppDocumentArchive: (instanceId, signal, progress) => requireChannel(instanceId).readDocumentArchive(signal, progress),
     readAppDocumentIdentity: (instanceId) => requireChannel(instanceId).readDocumentIdentity(),
-    loadAppDocumentArchive: (instanceId, archive, signal, progress) => requireChannel(instanceId).loadDocumentArchive(archive, signal, progress),
+    loadAppDocumentArchive: (instanceId, archive, signal, progress) => documentReplacingLoadV1(instanceId, () => requireChannel(instanceId).loadDocumentArchive(archive, signal, progress)),
     inspectAppDocumentArchive: (instanceId, archive, signal, progress) => requireChannel(instanceId).inspectDocumentArchive(archive, signal, progress),
     readAppDocumentReplayCoverage: (instanceId, documentId, inspectionOperation, frames, signal, progress) => requireChannel(instanceId).readDocumentReplayCoverage(documentId, inspectionOperation, frames, signal, progress),
     copyAppDocumentArchive: (instanceId, archive, signal, progress) => requireChannel(instanceId).copyDocumentArchive(archive, signal, progress),
```
