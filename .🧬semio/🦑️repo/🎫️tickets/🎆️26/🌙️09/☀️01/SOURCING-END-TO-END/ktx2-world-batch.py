from pathlib import Path
import os
changes={}; originals={}
def get(path):
 path=Path(path)
 if path not in originals: originals[path]=path.read_text() if path.exists() else None
 return changes.get(path,originals[path] or '')
def put(path,text):
 path=Path(path);get(path);changes[path]=text
def replace(path,old,new):
 text=get(path);assert text.count(old)==1,(str(path),old[:80],text.count(old));put(path,text.replace(old,new))
ui=Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🗿️framework-exports/gltf-preview.ts')
replace(ui,'export async function prepareGltfPreviewDecodersV1(loader: GLTFLoader, data: LoadArguments[0], signal?: AbortSignal): Promise<() => Promise<void>> {\n  return configureGltfDecodersV1(loader, gltfCompressionExtensions(data), undefined, signal);\n}', '''export async function prepareGltfPreviewDecodersV1(loader: GLTFLoader, data: LoadArguments[0], signal?: AbortSignal, renderer?: WebGLRenderer): Promise<() => Promise<void>> {
  return configureGltfDecodersV1(loader, gltfCompressionExtensions(data), renderer, signal);
}

/** 🎨️ Identifies texture formats that require the exact live renderer. */
export function gltfNeedsRendererV1(data: LoadArguments[0]): boolean { return gltfCompressionExtensions(data).has("KHR_texture_basisu"); }''')
root=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost')
parser=root/'🌐️http-mesh-transfer/🧩️gltf/🟦️.ts'
replace(parser,'import type { GLTFLoader } from "@semio-tech/ui-react";', 'import type { GLTFLoader, WebGLRenderer } from "@semio-tech/ui-react";')
replace(parser,'  signal: AbortSignal,\n): ReturnType<Loader["parseAsync"]> {', '  signal: AbortSignal,\n  renderer?: WebGLRenderer,\n): ReturnType<Loader["parseAsync"]> {')
replace(parser,'prepareGltfPreviewDecodersV1(loader, root.body, signal)', 'prepareGltfPreviewDecodersV1(loader, root.body, signal, renderer)')

custody=r'''/** 🫙️ Retains source bytes across preopen and Canvas parses under the last source lease. */
export function createWorldGlbRootsV1<T>(start: (url: string, signal: AbortSignal) => Promise<T>, retire: (url: string) => void = () => {}, measure: (value: T) => number = () => 0, maximumUnclaimedBytes = 128 * 1024 * 1024) {
  type Entry = { controller: AbortController; promise?: Promise<T>; owners: number; borrowers: number; demands: number; bytes: number; handedOff: boolean; status: "idle" | "pending" | "ready" | "failed" | "evicted"; value?: T; error?: unknown };
  const entries = new Map<string, Entry>();
  let retainedBytes = 0;
  function evict(row: Entry): void {
    if (row.status !== "ready") return;
    retainedBytes -= row.bytes; row.bytes = 0; row.value = undefined; row.promise = undefined; row.status = "evicted";
  }
  function trim(): void {
    for (const row of entries.values()) {
      if (retainedBytes <= maximumUnclaimedBytes) break;
      if (row.status === "ready" && !row.borrowers && !row.demands) evict(row);
    }
  }
  function begin(url: string, row: Entry): void {
    const controller = new AbortController(); row.controller = controller; row.status = "pending"; row.value = undefined; row.error = undefined; row.handedOff = false; row.borrowers = 0; row.bytes = 0;
    const promise = Promise.resolve().then(() => { controller.signal.throwIfAborted(); return start(url, controller.signal); }).then(value => {
      if (entries.get(url) !== row || row.controller !== controller || controller.signal.aborted) throw controller.signal.reason;
      let bytes: number;
      try { bytes = measure(value); } catch (error) { row.error = error; row.status = "failed"; throw error; }
      if (!Number.isSafeInteger(bytes) || bytes < 0 || !Number.isSafeInteger(retainedBytes + bytes)) { const error = new Error("Invalid mesh source size"); row.error = error; row.status = "failed"; throw error; }
      row.value = value; row.status = "ready"; row.bytes = bytes; retainedBytes += bytes;
      if (row.handedOff && !row.borrowers) evict(row); else trim();
      return value;
    }, error => { if (entries.get(url) === row && row.controller === controller) { row.error = error; row.status = "failed"; } throw error; });
    row.promise = promise; void promise.catch(() => {});
  }
  function retain(url: string): () => void {
    let entry = entries.get(url);
    if (!entry) {
      const row = { controller: new AbortController(), owners: 0, borrowers: 0, demands: 0, bytes: 0, handedOff: false, status: "idle" } as Entry;
      entry = row; entries.set(url, row);
    }
    const owned = entry; owned.owners++;
    let active = true;
    return () => {
      if (!active) return; active = false; owned.owners--;
      if (owned.owners !== 0) return;
      queueMicrotask(() => {
        if (owned.owners || entries.get(url) !== owned) return;
        entries.delete(url); evict(owned); owned.controller.abort(new DOMException("Mesh source released", "AbortError")); retire(url);
      });
    };
  }
  function entryFor(url: string): Entry {
    const entry = entries.get(url); if (!entry || !entry.owners) throw new Error("Mesh source has no owner");
    if (entry.status === "idle" || entry.status === "evicted") begin(url, entry);
    return entry;
  }
  function load(url: string): Promise<T> { try { return entryFor(url).promise!; } catch (error) { return Promise.reject(error); } }
  function read(url: string): T {
    const entry = entryFor(url);
    if (entry.status === "pending") throw entry.promise!;
    if (entry.status === "failed") throw entry.error;
    return entry.value!;
  }
  async function borrow(url: string, signal: AbortSignal): Promise<{ value: T; release: () => void }> {
    signal.throwIfAborted();
    const entry = entryFor(url), controller = entry.controller; entry.borrowers++; entry.handedOff = true;
    let active = true;
    const release = () => {
      if (!active) return; active = false;
      if (entry.controller !== controller) return;
      entry.borrowers--;
      if (!entry.borrowers && entry.handedOff && entry.status === "ready") evict(entry);
    };
    const stopped = Promise.withResolvers<never>(), cancel = () => stopped.reject(signal.reason);
    signal.addEventListener("abort", cancel, { once: true });
    try {
      if (signal.aborted) cancel();
      const value = await Promise.race([entry.promise!, stopped.promise]); entry.handedOff = true;
      signal.throwIfAborted(); if (!entry.owners || entries.get(url) !== entry || entry.controller !== controller) throw new DOMException("Mesh source released", "AbortError");
      return { value, release };
    } catch (error) { release(); throw error; }
    finally { signal.removeEventListener("abort", cancel); }
  }
  function demand(url: string): () => void {
    const entry = entries.get(url); if (!entry || !entry.owners) return () => {};
    entry.demands++; let active = true;
    return () => { if (!active) return; active = false; entry.demands--; trim(); };
  }
  return { retain, demand, load, read, borrow, retainedBytes: () => retainedBytes, state: (url: string) => entries.get(url)?.status, has: (url: string) => Boolean(entries.get(url)?.owners), resetFailed: (url: string) => { const entry = entries.get(url); if (entry?.status === "failed" && entry.owners) begin(url, entry); } };

}

/** 🎨️ One capability lifetime for one exact renderer and one WebGL context generation. */
export function createWorldRendererScopeV1(renderer: { domElement: EventTarget; getContext(): object }) {
  let context = renderer.getContext(), generation = 0, lost = false, closed = false;
  let waiting: PromiseWithResolvers<void> | undefined;
  const listeners = new Set<() => void>(), retirements = new Set<() => void>();
  const notify = () => { for (const listener of listeners) listener(); };
  const retire = () => { for (const callback of [...retirements]) callback(); retirements.clear(); };
  const lose = () => { if (closed || lost) return; lost = true; waiting ??= Promise.withResolvers<void>(); generation++; retire(); notify(); };
  const restore = () => { if (closed) return; context = renderer.getContext(); lost = false; generation++; retire(); waiting?.resolve(); waiting = undefined; notify(); };
  renderer.domElement.addEventListener("webglcontextlost", lose);
  renderer.domElement.addEventListener("webglcontextrestored", restore);
  return {
    renderer, current: () => !closed && !lost && context === renderer.getContext(), generation: () => generation,
    whenReady: () => { if (closed) return Promise.reject(new Error("Renderer retired")); if (!lost && context !== renderer.getContext()) return Promise.reject(new Error("Renderer context changed without restoration")); if (!lost) return Promise.resolve(); return (waiting ??= Promise.withResolvers<void>()).promise; },
    subscribe: (listener: () => void) => { listeners.add(listener); return () => { listeners.delete(listener); }; },
    onRetire: (callback: () => void) => { if (closed || lost || context !== renderer.getContext()) { callback(); return () => {}; } retirements.add(callback); return () => { retirements.delete(callback); }; },
    close: () => { if (closed) return; closed = true; renderer.domElement.removeEventListener("webglcontextlost", lose); renderer.domElement.removeEventListener("webglcontextrestored", restore); lost = true; generation++; retire(); waiting?.resolve(); waiting = undefined; notify(); listeners.clear(); },
  };
}
'''
put(root/'🌐️http-mesh-transfer/🧩️gltf/🫙️custody.ts',custody)

facade=Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/gltf-preview.ts')
replace(facade,'export { prepareGltfPreviewDecodersV1 }','export { prepareGltfPreviewDecodersV1, gltfNeedsRendererV1 }')
glb=root/'🧩️glb-surface/🟦️.tsx'
replace(glb,'import { acceptWorldGltfResultV1, discardWorldGltfV1, parseWorldGlb }', 'import { createWorldGlbRootsV1, createWorldRendererScopeV1 } from "../🌐️http-mesh-transfer/🧩️gltf/🫙️custody.ts";\nimport { gltfNeedsRendererV1 } from "@semio-tech/ui-react/gltf-preview";\nimport { acceptWorldGltfResultV1, discardWorldGltfV1, parseWorldGlb }')
s=get(glb);a=s.index('const httpBodies = worldHttpMeshTransfers();');b=s.index('/** 📊️ Lists active, known-length transfers',a)
replacement=r'''const httpBodies = worldHttpMeshTransfers();
const activeHttpAssets = new Map<string, Map<string, number>>();
const scopedWorldRetirements = new Map<string, Set<() => void>>();
const worldRootKinds = new Map<string, boolean>();
const neutralWorldAssets = new Set<string>();

function retireScopedWorldAssets(url: string): void {
  worldRootKinds.delete(url);
  for (const retire of [...(scopedWorldRetirements.get(url) ?? [])]) retire();
}

async function readTrackedWorldMesh(url: string, dependency: string, signal: AbortSignal) {
  let active = activeHttpAssets.get(url);
  if (!active) activeHttpAssets.set(url, active = new Map());
  active.set(dependency, (active.get(dependency) ?? 0) + 1); worldMeshProgressEvents.update();
  try { return await readWorldMeshDependency(httpBodies, dependency, signal); }
  finally {
    const count = active.get(dependency)! - 1;
    if (count) active.set(dependency, count); else active.delete(dependency);
    if (!active.size && activeHttpAssets.get(url) === active) activeHttpAssets.delete(url);
    worldMeshProgressEvents.update();
  }
}

const worldGlbRoots = createWorldGlbRootsV1(async (url, signal) => {
  if (!pageByteFileSources.ownsResolvedUrl(url)) {
    const source = await readTrackedWorldMesh(url, url, signal); signal.throwIfAborted();
    worldRootKinds.set(url, gltfNeedsRendererV1(source.body)); return source;
  }
  const response = await fetch(url, { signal });
  if (!response.ok) throw new Error(`Mesh request failed (${response.status})`);
  const body = await response.arrayBuffer(); signal.throwIfAborted();
  worldRootKinds.set(url, gltfNeedsRendererV1(body));
  return { body, baseUrl: url.slice(0, url.lastIndexOf("/") + 1), mediaType: response.headers.get("content-type") ?? "" };
}, retireScopedWorldAssets, source => source.body.byteLength);

async function startWorldGlbAsset(url: string, signal: AbortSignal, renderer?: WebGLRenderer) {
  const lease = await worldGlbRoots.borrow(url, signal);
  try {
    const required = gltfNeedsRendererV1(lease.value.body);
    if (required !== Boolean(renderer)) throw new Error("Mesh source changed during renderer selection");
    const loaded = await parseWorldGlb(new GLTFLoader(), lease.value, dependency => readTrackedWorldMesh(url, dependency, signal), signal, renderer);
    return acceptWorldGltfResultV1(loaded, signal);
  } finally { lease.release(); }
}
const httpAssets = ownedWorldMeshRequests((url, signal) => startWorldGlbAsset(url, signal), url => { loadingHttpAssets.delete(url); useLoader.clear(MountedWorldGlbLoader, url); });

'''
put(glb,s[:a]+replacement+s[b:])
replace(glb,'  const release = httpAssets.retain(url);\n  let active = true;', '  const release = httpAssets.retain(url);\n  const releaseRoot = worldGlbRoots.retain(url);\n  let active = true;')
replace(glb,'    release();\n  };\n}\n\nexport class WorldGlbLoader', '    release(); releaseRoot();\n  };\n}\n\nexport class WorldGlbLoader')
replace(glb,'    const releaseDirect = this.sourceOwned ? undefined : httpAssets.retain(url);\n    const job', '    const releaseDirect = this.sourceOwned ? undefined : httpAssets.retain(url);\n    const releaseDirectRoot = releaseDirect ? worldGlbRoots.retain(url) : undefined;\n    const job')
replace(glb,'delivery.ownerless--; releaseDirect();', 'delivery.ownerless--; releaseDirect(); releaseDirectRoot?.();')
replace(glb,'        publishedWorldAssets.add(loaded);\n        onLoad(loaded);', '        publishedWorldAssets.add(loaded);\n        if (this.sourceOwned) neutralWorldAssets.add(url);\n        onLoad(loaded);')
replace(glb,'  useLoader.preload(MountedWorldGlbLoader, delivery);\n  let active = true;\n  return { ready: loadingHttpAssets.get(delivery)?.promise ?? Promise.resolve(),', '''  let active = true;
  const ready = (neutralWorldAssets.has(delivery) || (worldGlbRoots.state(delivery) === "evicted" && worldRootKinds.get(delivery) === true) ? Promise.resolve(undefined) : worldGlbRoots.load(delivery)).then(root => {
    if (!active || !worldGlbRoots.has(delivery)) throw new DOMException("Mesh source released", "AbortError");
    if (!root || gltfNeedsRendererV1(root.body)) return;
    useLoader.preload(MountedWorldGlbLoader, delivery);
    return loadingHttpAssets.get(delivery)?.promise;
  });
  return { ready,''')
replace(glb,'  if (delivery !== undefined) { loadingHttpAssets.delete(delivery); useLoader.clear(MountedWorldGlbLoader, delivery); }','  if (delivery !== undefined) { worldGlbRoots.resetFailed(delivery); neutralWorldAssets.delete(delivery); resetFailedScopedWorldAssets(delivery); loadingHttpAssets.delete(delivery); useLoader.clear(MountedWorldGlbLoader, delivery); }')

scope=r'''type WorldGltfV1 = Awaited<ReturnType<GLTFLoader["parseAsync"]>>;
type ScopedWorldAssetV1 = { readonly promise: Promise<WorldGltfV1>; failed: boolean; result?: WorldGltfV1; stop(): void };
type WorldRendererEntryV1 = { guard: ReturnType<typeof createWorldRendererScopeV1>; generation: number; consumers: number; loader?: typeof GLTFLoader; assets: Map<string, ScopedWorldAssetV1>; owners: Map<string, number> };
const worldRendererEntries = new WeakMap<WebGLRenderer, WorldRendererEntryV1>();
const scopedWorldFailures = new Map<string, Set<() => void>>();
function resetFailedScopedWorldAssets(url: string): void { for (const stop of [...(scopedWorldFailures.get(url) ?? [])]) stop(); }

function worldRendererEntry(renderer: WebGLRenderer): WorldRendererEntryV1 {
  let entry = worldRendererEntries.get(renderer);
  if (!entry) { entry = { guard: createWorldRendererScopeV1(renderer), generation: -1, consumers: 0, assets: new Map(), owners: new Map() }; worldRendererEntries.set(renderer, entry); }
  return entry;
}
function worldRendererLoader(entry: WorldRendererEntryV1): typeof GLTFLoader {
  const generation = entry.guard.generation();
  if (entry.loader && entry.generation === generation) return entry.loader;
  entry.generation = generation;
  class ScopedWorldGlbLoader extends GLTFLoader {
    override load(...args: Parameters<GLTFLoader["load"]>) {
      const [url, onLoad, , onError] = args;
      if (!entry.guard.current() || entry.guard.generation() !== generation || (!worldGlbRoots.has(url) || !entry.owners.has(url))) { onError?.(new DOMException("Renderer or source released", "AbortError")); return; }
      let asset = entry.assets.get(url);
      if (!asset) {
        const controller = new AbortController(); let active = true, unregister = () => {};
        let record!: ScopedWorldAssetV1;
        const stop = () => {
          if (!active) return; active = false; controller.abort(new DOMException("Renderer or source released", "AbortError"));
          if (record.result) discardWorldGltfV1(record.result);
          if (entry.assets.get(url) === record) entry.assets.delete(url);
          useLoader.clear(ScopedWorldGlbLoader, url); unregister();
          for (const registry of [scopedWorldRetirements, scopedWorldFailures]) { const set = registry.get(url); set?.delete(stop); if (!set?.size) registry.delete(url); }
        };
        const promise = Promise.resolve().then(() => {
          if (!active || !entry.guard.current() || entry.guard.generation() !== generation || !worldGlbRoots.has(url) || !entry.owners.has(url)) throw new DOMException("Renderer or source released", "AbortError");
          return startWorldGlbAsset(url, controller.signal, entry.guard.renderer as WebGLRenderer);
        }).then(result => {
          if (!active || !entry.guard.current() || entry.guard.generation() !== generation || !worldGlbRoots.has(url) || !entry.owners.has(url)) { discardWorldGltfV1(result); throw new DOMException("Renderer or source released", "AbortError"); }
          record.result = result; return result;
        }, error => {
          if (active) { record.failed = true; let set = scopedWorldFailures.get(url); if (!set) scopedWorldFailures.set(url, set = new Set()); set.add(stop); }
          throw error;
        });
        record = { promise, failed: false, stop }; asset = record; entry.assets.set(url, record);
        let set = scopedWorldRetirements.get(url); if (!set) scopedWorldRetirements.set(url, set = new Set()); set.add(stop);
        unregister = entry.guard.onRetire(stop);
      }
      void asset.promise.then(result => {
        if (!entry.guard.current() || entry.guard.generation() !== generation || (!worldGlbRoots.has(url) || !entry.owners.has(url))) { onError?.(new DOMException("Renderer or source released", "AbortError")); return; }
        onLoad(result);
      }, error => onError?.(error));
    }
  }
  entry.loader = ScopedWorldGlbLoader;
  return ScopedWorldGlbLoader;
}

function retainWorldRendererSource(entry: WorldRendererEntryV1, url: string): (() => void) | undefined {
  const attach = (delivery: string) => {
    entry.owners.set(delivery, (entry.owners.get(delivery) ?? 0) + 1);
    const releaseDemand = worldGlbRoots.demand(delivery);
    let active = true;
    return () => {
      if (!active) return; active = false; releaseDemand();
      const count = entry.owners.get(delivery)! - 1;
      if (count) { entry.owners.set(delivery, count); return; }
      entry.owners.delete(delivery);
      queueMicrotask(() => { if (!entry.owners.has(delivery)) entry.assets.get(delivery)?.stop(); });
    };
  };
  if (parseByteFileUrl(url)) {
    let release: (() => void) | undefined;
    const source = pageByteFileSources.retain(url, delivery => { release = attach(delivery); });
    return () => { release?.(); source(); };
  }
  const delivery = worldGlbDeliveryUrl(url);
  return /^https?:\/\//u.test(delivery) ? attach(delivery) : undefined;
}

/** 🧷️ Retains both the source and its exact mounted Canvas parse lifetime. */
export function WorldGlbAsset(props: React.ComponentProps<typeof WorldMeshAsset>) {
  const renderer = useThree(state => state.gl) as WebGLRenderer;
  const entry = worldRendererEntry(renderer);
  React.useLayoutEffect(() => {
    entry.consumers++; let active = true;
    return () => {
      if (!active) return; active = false; entry.consumers--;
      queueMicrotask(() => {
        if (entry.consumers || worldRendererEntries.get(renderer) !== entry) return;
        entry.guard.close(); worldRendererEntries.delete(renderer);
      });
    };
  }, [entry, renderer]);
  const retain = React.useCallback((url: string) => {
    const source = props.retainSource?.(url), rendererSource = retainWorldRendererSource(entry, url);
    return () => { rendererSource?.(); source?.(); };
  }, [entry, props.retainSource]);
  return <WorldMeshAsset {...props} retainSource={retain} />;
}

/** 🎨️ Reuses neutral parsing and scopes Basis results to the Canvas capability that decoded them. */
function useWorldGlb(url: string) {
  const renderer = useThree(state => state.gl) as WebGLRenderer;
  const entry = worldRendererEntry(renderer);
  React.useSyncExternalStore(entry.guard.subscribe, entry.guard.generation, entry.guard.generation);
  const delivery = worldGlbLoaderUrl(url);
  let Loader: typeof GLTFLoader = MountedWorldGlbLoader;
  if (/^https?:\/\//u.test(delivery) || pageByteFileSources.ownsResolvedUrl(delivery)) {
    const basisCached = entry.assets.has(delivery);
    const needsRenderer = basisCached || (!neutralWorldAssets.has(delivery) && gltfNeedsRendererV1(worldGlbRoots.read(delivery).body));
    if (needsRenderer) {
      if (!entry.guard.current()) throw entry.guard.whenReady();
      Loader = worldRendererLoader(entry);
    }
  }
  return useLoader(Loader, delivery);
}

'''
s=get(glb);needle='export function GlbInstanceMesh({'
assert s.count(needle)==1;s=s.replace(needle,scope+needle);s=s.replace('useLoader(MountedWorldGlbLoader, worldGlbLoaderUrl(url))','useWorldGlb(url)');assert s.count('useWorldGlb(url)')==4;put(glb,s)

replace(glb,'import { worldMeshProgressEvents, type WorldMeshProgress, type WorldMeshDownload }', 'import { WorldMeshAsset } from "../⏳️mesh-loading/🟦️.tsx";\nimport { worldMeshProgressEvents, type WorldMeshProgress, type WorldMeshDownload }')
callers=[root/'🟦️.tsx',root/'🛤️tool-run-trace-lane/🟦️.tsx',root/'🗂️catalogue-drop/🟦️.tsx',root/'🧱️instance-layers/🧊️instance-node/🟦️.tsx']
for file in callers:
 s=get(file);lines=s.splitlines(keepends=True)
 for i,line in enumerate(lines):
  if 'import {' in line and 'glb-surface/🟦️.tsx' in line: lines[i]=line.replace('import { ', 'import { WorldGlbAsset, ',1)
  elif 'import { WorldMeshAsset } from ' in line and 'mesh-loading/🟦️.tsx' in line:lines[i]=''
  elif 'import { WorldMeshAsset, ' in line and 'mesh-loading/🟦️.tsx' in line:lines[i]=line.replace('WorldMeshAsset, ','',1)
 s=''.join(lines);assert '<WorldMeshAsset' in s and '</WorldMeshAsset>' in s
 s=s.replace('<WorldMeshAsset','<WorldGlbAsset').replace('</WorldMeshAsset>','</WorldGlbAsset>');put(file,s)

replace(ui,'      void cleanup?.();','      void cleanup?.().catch(() => {});')
replace(ui,'  let finished = false, retirement: Promise<void> | undefined;','  let finished = false, retirement: Promise<void> | undefined;\n  let transcodeFailed = false, transcodeError: unknown;')
replace(ui,'    releases.forEach(release => release());\n  })();','    releases.forEach(release => release());\n    if (transcodeFailed) throw transcodeError;\n  })();')
replace(ui,'return parse(buffer, texture => { try { loaded?.(texture); } finally { settle(); } }, error => { try { failed?.(error); } finally { settle(); } });','return parse(buffer, texture => { try { loaded?.(texture); } finally { settle(); } }, error => { transcodeFailed = true; transcodeError = error ?? new Error("KTX2 transcode failed"); try { failed?.(error); } finally { settle(); } });')
replace(ui,'        } catch (error) { settle(); throw error; }','        } catch (error) { transcodeFailed = true; transcodeError = error; settle(); throw error; }')
replace(ui,'return parse(buffer, texture =>','return parse(buffer.slice(0), texture =>')
if os.getenv("KTX2_STAGE_DUMP") == "1":
 import base64,json
 print("KTX2_STAGE="+base64.b64encode(json.dumps({str(path):value for path,value in changes.items()},ensure_ascii=False).encode()).decode())
else:
 print(f"KTX2 world batch validated: {len(changes)} files; source remains unapplied")
