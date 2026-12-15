/** 🧊️ Public WGPU mirror and World3D smoke observations. */
export type Node = { key: string; window: string; label: string; valueText: string | null; valueNow: string | null; valueMax: string | null; disabled: boolean; selected: string | null };
export type Run = { scope: string; status: string; progress: string };
export function readRun(nodes: readonly Node[]): Run | null {
  const status = nodes.filter(node => /(?:^|[/.␟])framework\.toolRun\..*\.status$/u.test(node.key)).at(-1);
  if (!status) return null;
  const scope = status.key.slice(0, -7);
  const meter = nodes.find(node => node.key === scope + ".progress");
  return { scope, status: status.label.trim(), progress: meter?.valueNow && meter.valueMax ? meter.valueNow + " of " + meter.valueMax : meter?.valueText ?? "" };
}
export function complete(run: Run | null): boolean {
  if (!run || !/^(Finalized|Abgeschlossen)/u.test(run.status)) return false;
  const progress = /(?:^|:\s*)(\d+)\s+(?:of|von)\s+(\d+)(?:\s|$)/u.exec(run.progress.trim());
  return progress !== null && Number(progress[1]) === 3 && Number(progress[2]) === 3;
}
type Mesh = { id: string; positions: number; indices: number };
type Instance = { id: string; meshId: string };
type Surface = { surfaceId: string; paneId: string; rect: number[]; meshes: Mesh[]; instances: Instance[] };
export function solvedWorld(raw: unknown): boolean {
  const dump = raw as { windowId?: string; surfaces?: Surface[] } | null;
  if (dump?.windowId !== "wfc-3d-preview" || !Array.isArray(dump.surfaces)) return false;
  const scene = dump.surfaces.find(surface => surface.surfaceId === "wfc-3d-preview" && surface.paneId === "wfc.3d.preview");
  if (!scene || !Array.isArray(scene.rect) || scene.rect.length !== 4 || !(scene.rect[2] > 0 && scene.rect[3] > 0) || !Array.isArray(scene.instances) || !Array.isArray(scene.meshes) || scene.instances.length !== 3 || new Set(scene.instances.map(instance => instance.id)).size !== 3) return false;
  return scene.instances.every(instance => instance.id.length > 0 && scene.meshes.some(mesh => mesh.id === instance.meshId && mesh.positions >= 9 && mesh.indices >= 3));
}

export function emptyWorld(raw: unknown): boolean {
  const dump = raw as { windowId?: string; surfaces?: Surface[] } | null;
  if (dump?.windowId !== "wfc-3d-preview" || !Array.isArray(dump.surfaces)) return false;
  const scene = dump.surfaces.find(surface => surface.surfaceId === "wfc-3d-preview" && surface.paneId === "wfc.3d.preview");
  return !!scene && Array.isArray(scene.rect) && scene.rect.length === 4 && scene.rect[2] > 0 && scene.rect[3] > 0 && Array.isArray(scene.instances) && scene.instances.length === 0;
}

/** 🟢️ The accessible toggle state witnesses the active tool. */
export function toolActive(node: { pressed?: string | null; selected?: string | null } | null): boolean { return node?.pressed === "true" || node?.selected === "true"; }
