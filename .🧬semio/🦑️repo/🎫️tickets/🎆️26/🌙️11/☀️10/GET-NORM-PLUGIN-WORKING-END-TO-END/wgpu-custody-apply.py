from pathlib import Path
import io, tarfile
r=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge')
p=next(r.rglob('🧾️typed-operations-and-handle/🟦️.ts'))
callers=[next(r.rglob(s)) for s in ('📞️extension-and-request-actors/🟦️.ts','🖼️render-and-turn-drivers/🟦️.ts','🧲️contributions-and-backbone/🟦️.ts')]
paths=[p,*callers]; before={f:f.read_bytes() for f in paths}; times={f:f.stat().st_mtime_ns for f in paths}
def sub(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
s=before[p].decode();s='import { TypedOperationRouter } from "../../../../🧱️elements/🔌️PluginRuntime/📬️typed-result/🟦️.ts";\n'+s
anchor='/** 📬️ The wgpu host\'s half of the typed-operation result exchange.'
add='''type WgpuDownload = { operation: bigint; effect: WireVariant };
const downloadRouters = new Map<number, TypedOperationRouter>();
const downloadQueues = new Map<number, WgpuDownload[]>();
const downloadObservers = new Map<number, Set<() => void>>();
function enqueueWgpuDownload(instance: number, effect: WireVariant): void {
  const value = effect.val as { data?: unknown } | undefined;
  if (!value || typeof value.data !== "string" || !/^[1-9][0-9]*$/u.test(value.data)) throw new Error("wgpu-download.invalid-owner");
  const queue = downloadQueues.get(instance) ?? [];
  if (queue.length >= 32) throw new Error("wgpu-download.capacity");
  queue.push({ operation: BigInt(value.data), effect });
  downloadQueues.set(instance, queue);
  for (const listener of downloadObservers.get(instance) ?? []) listener();
}
function downloadRouter(instance: number): TypedOperationRouter {
  let router = downloadRouters.get(instance);
  if (!router) {
    router = new TypedOperationRouter();
    router.subscribeClaimedDownload(instance, effect => enqueueWgpuDownload(instance, effect));
    downloadRouters.set(instance, router);
  }
  return router;
}
export function subscribeWgpuDownloads(instance: number, listener: () => void): () => void {
  const observers = downloadObservers.get(instance) ?? new Set<() => void>();
  observers.add(listener); downloadObservers.set(instance, observers);
  if (downloadQueues.get(instance)?.length) listener();
  return () => { observers.delete(listener); if (!observers.size) downloadObservers.delete(instance); };
}
export function takeWgpuDownloads(instance: number): WgpuDownload[] {
  const queue = downloadQueues.get(instance) ?? []; downloadQueues.delete(instance); return queue;
}
export function completeWgpuDownload(instance: number, operation: bigint): void {
  const effect = downloadRouters.get(instance)?.takeDownload(instance, operation);
  if (effect) enqueueWgpuDownload(instance, effect);
}
export function retireWgpuDownloads(instance: number): void {
  downloadRouters.get(instance)?.closeAll(); downloadRouters.delete(instance); downloadQueues.delete(instance); downloadObservers.delete(instance);
}

'''
s=sub(s,anchor,add+anchor)
s=sub(s,'  observe(turns: readonly WireTurnResult[]): void {','  async observe(turns: readonly WireTurnResult[]): Promise<void> {')
s=sub(s,'      this.#terminal ||= scan.terminal;','      this.#terminal ||= scan.terminal;\n      const call = downloadRouter(this.instanceId).open("wgpu", false);\n      try { await call.accept(turn.effects); } finally { call.close(); }')
changes={p:s}
for f in callers:
 s=before[f].decode(); assert 'drive.observe(' in s
 s=s.replace('drive.observe(', 'await drive.observe(');changes[f]=s
backup=Path('/Users/ueli/.cache/semio-norms-custody/wgpu-custody-pre-20261213T2156Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
 for f,b in before.items():
  info=tarfile.TarInfo(str(f));info.size=len(b);dest.addfile(info,io.BytesIO(b))
assert all(f.read_bytes()==b and f.stat().st_mtime_ns==times[f] for f,b in before.items())
for f,s in changes.items(): f.write_text(s)
print('installed WGPU typed-page custody',backup)
