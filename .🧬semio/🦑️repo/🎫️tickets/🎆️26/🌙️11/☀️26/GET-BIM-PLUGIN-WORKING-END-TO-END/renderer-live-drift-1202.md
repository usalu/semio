# 🔀 Renderer live drift review, 29 December

Read-only comparison against prior overlay-rebase-review-1229.md inventory and current live. This is a proposed two-way reconciliation; captured original live bytes were not established. Recheck full hashes immediately before staging and review dependent tests. No files below were changed.

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts`

Current live SHA-256 `4080f6dbe58e7f11beed2ce89e99c83c456cd04cf9a03222ff731afa835fe1bf`; overlay SHA-256 `0ff0b9898f5cc7f070a6a31c036b0eb8e46cc27d505a888c9bbd72618820f5af`; proposed SHA-256 `3f60ec080f3460376905b6bb1a1023a91de20b50479455346eac458b0d3cb783`. Preserve current live inspection while adding the overlay replacement/session generation behavior.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts
@@ -121,6 +121,44 @@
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

Current live SHA-256 `7639b7a4b75bf24e16088decc3d83b3a0fc78d463ef2da35248d300dfe5acb64`; overlay SHA-256 `7b18f1d4f32bd5004e72e8c520423f4fd8e6f0d3305648aa498a04b52391dc7f`; proposed SHA-256 `ad6da1b0c309907a697ec8cfc08b5be22c9c3aad306622929d57ba28ecfeebd4`. Preserve current live inspection while adding the overlay replacement/session generation behavior.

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
     copyAppDocumentArchive: (instanceId, archive, signal, progress) => requireChannel(instanceId).copyDocumentArchive(archive, signal, progress),
     mergeAppDocumentArchive: (instanceId, archive, signal, progress) => requireChannel(instanceId).mergeDocumentArchive(archive, signal, progress),
```

Validate inspection dispatch as well as successful, failed and cancelled document replacement and stale-session handling. Recheck related channel signatures and call sites before staging. The independent hub lock blocker remains.

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🟦️.ts`

Current live SHA-256 `f342fa8be557b6786da175422cabb1ea8a604d5e24d7bef9dc2bb51d9a027693`; overlay SHA-256 `6ba80560e38cc27d7f1948a075aae03ccbaccc0c7a4c98283a30aaeaffce7d1a`; proposed SHA-256 `3c6aeb3355ef2b53678df4994830cff04058ae83e0dd5636c490884d02646550`. The current receipt passes covered local edit IDs through to the worker. Reversing only that receipt line reconstructs the captured live SHA-256 `626492936ce09fd10e671bd9985f9c64a533dc726a6d10cbde5360b2661b119f`; the complete overlay difference from that exact capture is the volatile-folder import and startup message. Keep both changes.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🟦️.ts
@@ -3,6 +3,7 @@
  * 🧱️ Child hook module of {@link ../🟦️.tsx | ShellHost}: `useBackboneWorker` runs the original statements in order and returns the bindings later hooks and the render read; the parent merges them into the shared core object.
  */
 
+import { VOLATILE_FOLDER_MESSAGE } from "../../../../../🏪️store/👷️worker/🫥️volatile-folder/🟦️.ts";
 import { directorySessionAuthorityIsCurrentV1 } from "@semio-tech/framework/directory/session-refresh";
 import { useCallback, useRef, useState } from "../../⚛️react-port/🟦️.ts";
 // #region 🔌️Adapters
@@ -132,6 +133,7 @@
   const ensureBackboneWorker = useCallback((): Worker => {
     if (backboneWorkerRef.current) return backboneWorkerRef.current;
     const worker = backboneWorkerFactory?.() ?? new Worker(new URL("../../../../../🏪️store/👷️worker/🟦️.ts", import.meta.url), { type: "module" });
+    if (document.documentElement.dataset.semioStore === "volatile") worker.postMessage({ kind: VOLATILE_FOLDER_MESSAGE });
     worker.postMessage({wire:encodeBackboneWorkerRequest({kind:"service-contributions",services:documentServiceInventoryRef.current})});
     const streams = announcedPageStreams();
     if (streams instanceof StreamMuxChannelV1) {
```
