# Supersede cancellation candidate — 20:46

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts`

Current live SHA-256 `242ac50b2fe03d5ba72541ed9327a50dc7cdb612c0a6dd666cfa42547784535d`; proposed SHA-256 `f6edf5baadfc688580192d1c134128e86d8b469c49884e3a53f3ed879bac1eea`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts
@@ -13,13 +13,29 @@
 /** ⏱️ How long a replacement waits for the library to confirm the shown document before it asks. */
 export const SUPERSEDE_STORE_PATIENCE_MS_V1 = 10_000;
 
+type SupersedeMutationHoldV1 = (pending: Promise<unknown>) => void;
+
+function awaitSupersedeProbeV1<T>(pending: PromiseLike<T> | T, signal?: AbortSignal): Promise<T> {
+  if (signal === undefined) return Promise.resolve(pending);
+  return new Promise<T>((resolve, reject) => {
+    const abort = () => { signal.removeEventListener("abort", abort); reject(signal.reason); };
+    signal.addEventListener("abort", abort, { once: true });
+    Promise.resolve(pending).then(value => { signal.removeEventListener("abort", abort); resolve(value); }, error => { signal.removeEventListener("abort", abort); reject(error); });
+    if (signal.aborted) abort();
+  });
+}
+
 /** 📚️ The replacement decision where the browser library keeps documents: the document stays in the list, so nothing is asked while it is stored or can be stored now. Only where
  * storing fails is the person asked, with staying, trying again and a file. */
 export function librarySupersedeTargetV1(ports: Readonly<{ alive(): boolean; stored(): boolean; store(): Promise<void>; wait(milliseconds: number): Promise<unknown>; saveFile(): Promise<boolean> }>): SupersedeTargetV1 {
-  const confirmed = async (signal?: AbortSignal): Promise<boolean> => {
+  const confirmed = async (signal?: AbortSignal, hold?: SupersedeMutationHoldV1): Promise<boolean> => {
     if (signal?.aborted) return false;
     if (ports.stored()) return true;
-    await ports.store().catch((error: unknown) => console.error("[os-shell] the document could not be stored before another takes its place", error));
+    const pending = Promise.resolve().then(() => hold && signal?.aborted ? undefined : ports.store());
+    hold?.(pending);
+    try { await (hold ? awaitSupersedeProbeV1(pending, signal) : pending); }
+    catch (error: unknown) { if (!signal?.aborted) console.error("[os-shell] the document could not be stored before another takes its place", error); }
+    if (signal?.aborted) return false;
     for (let waited = 0; waited < SUPERSEDE_STORE_PATIENCE_MS_V1 && !ports.stored() && !signal?.aborted; waited += 100) {
       await new Promise<void>((resolve, reject) => {
         const done = () => { signal?.removeEventListener("abort", done); resolve(); };
@@ -30,11 +46,11 @@
     }
     return !signal?.aborted && ports.stored();
   };
-  return Object.freeze({ name: null, alive: ports.alive, current: ports.alive, atRisk: async () => !(await confirmed()), save: async (signal?: AbortSignal) => ((await confirmed(signal)) ? "saved" : "failed"), saveFile: ports.saveFile });
+  return Object.freeze({ name: null, alive: ports.alive, current: ports.alive, atRisk: async (signal?: AbortSignal, hold?: SupersedeMutationHoldV1) => !(await confirmed(signal, hold)), save: async (signal?: AbortSignal) => ((await confirmed(signal)) ? "saved" : "failed"), saveFile: ports.saveFile });
 }
 
 /** 🎯️ The exact owner offered by the shell for one replacement decision. */
-export type SupersedeTargetV1 = Readonly<{ name: string | null; alive(): boolean; current(): boolean | Promise<boolean>; atRisk(): Promise<boolean>; save(signal?: AbortSignal): Promise<SupersedeSaveV1>; saveFile?(): Promise<boolean> }>;
+export type SupersedeTargetV1 = Readonly<{ name: string | null; alive(): boolean; current(): boolean | Promise<boolean>; atRisk(signal?: AbortSignal, hold?: SupersedeMutationHoldV1): Promise<boolean>; save(signal?: AbortSignal): Promise<SupersedeSaveV1>; saveFile?(): Promise<boolean> }>;
 
 /** 🔌️ Captures the owner once; no target means there is no document to protect. */
 export type SupersedePortsV1 = Readonly<{ capture(): SupersedeTargetV1 | null | Promise<SupersedeTargetV1 | null> }>;
@@ -46,6 +62,7 @@
   private shownName: string | null = null;
   private asking: { signal: AbortSignal; cancel(): void; saving: boolean } | null = null;
   private readonly listeners = new Set<() => void>();
+  private mutation: Promise<unknown> | null = null;
 
   /** 🏷️ The name the shell shows for its open document, which every message about that document uses. */
   naming(name: string | null): void {
@@ -76,7 +93,7 @@
   /** 🚪️ Allows the current request once its exact document owner permits replacement. */
   async allow(externalSignal?: AbortSignal): Promise<boolean> {
     const previous = this.asking;
-    if (externalSignal?.aborted || (previous !== null && (previous.saving || !previous.signal.aborted))) return false;
+    if (externalSignal?.aborted || this.mutation !== null || (previous !== null && (previous.saving || !previous.signal.aborted))) return false;
     const ports = this.ports;
     if (ports === null) return true;
     const controller = new AbortController(), { signal } = controller;
@@ -88,14 +105,18 @@
     const active = () => this.asking === request && !signal.aborted;
     try {
       let target: SupersedeTargetV1 | null;
-      try { target = await ports.capture(); } catch { return false; }
+      try { target = await awaitSupersedeProbeV1(ports.capture(), signal); } catch { return false; }
       if (!active()) return false;
       if (target === null) return true;
       const alive = (): boolean => { try { return active() && target!.alive(); } catch { return false; } };
-      const current = async (): Promise<boolean> => { try { return alive() && await target!.current() && alive(); } catch { return false; } };
+      const current = async (): Promise<boolean> => { try { return alive() && await awaitSupersedeProbeV1(target!.current(), signal) && alive(); } catch { return false; } };
       if (!await current() || !alive()) return false;
       let atRisk = true;
-      try { atRisk = await target.atRisk(); } catch {}
+      const hold: SupersedeMutationHoldV1 = pending => {
+        this.mutation = pending;
+        void pending.then(() => { if (this.mutation === pending) this.mutation = null; }, () => { if (this.mutation === pending) this.mutation = null; });
+      };
+      try { atRisk = await awaitSupersedeProbeV1(target.atRisk(signal, hold), signal); } catch {}
       if (!await current() || !alive()) return false;
       if (!atRisk) return true;
       let failed: SupersedePromptV1["failed"] = null;
```

The gate races only capture, current-owner reads and risk probes with its abort signal; the existing non-library owner capture and risk callbacks are identity/history reads. The library's initial risk probe holds a per-gate mutation fence before starting the store. A canceled caller may return, but any further replacement is promptly refused until the original store promise settles; late rejections are consumed. Library polling observes cancellation. Explicit user save retains its original waiting/custody semantics. This is limited to the supersede gate, not a global lock on other independent writers.

Test-first original red `20261229T204312378Z-61281-z0ko2s` (three cancellation cases); exact candidate six tests and 17 assertions `20261229T204547235Z-67344-zsxn4c` cover cancellation, mutation fence, late errors, polling and explicit-save custody. Existing Vitest gate and owner suites used the candidate alias, 17 passed `20261229T204547225Z-67345-5wo4u6`. Their fixture is an independent existing third-party runner; no mounted browser or full application build was run. Existing scope has another open path invoking `allow()` without forwarding its signal; this helper-only change does not change that separate caller.

No product source, stage, running queue, browser, Pages, Git state or build was changed. Recheck the live hash and other owner edits before applying; the proposed bytes are a ticket-generated projection, not a landed change.
