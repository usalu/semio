import type { SupersedeSaveV1, SupersedeTargetV1 } from "./🟦️.ts";

/** 🪪️ Captures both the presented program and its document identity for one replacement decision. */
export async function captureSupersedeTargetV1(ports: Readonly<{
  name: string | null;
  instanceId: number;
  alive(): boolean;
  identity(): Promise<Readonly<{ app_instance_id: number; parent_document_id: string | null; base_revision: bigint }>>;
  atRisk(): Promise<boolean>;
  save(current: () => Promise<boolean>, alive: () => boolean, revision: bigint): Promise<SupersedeSaveV1>;
}>): Promise<SupersedeTargetV1> {
  if (!ports.alive()) throw new Error("supersede.owner-retired");
  const captured = await ports.identity();
  if (!ports.alive() || captured.app_instance_id !== ports.instanceId) throw new Error("supersede.owner-retired");
  let atRisk = false;
  const current = async (): Promise<boolean> => {
    if (!ports.alive() || (atRisk && captured.parent_document_id === null)) return false;
    const live = await ports.identity();
    return ports.alive() && live.app_instance_id === captured.app_instance_id && live.parent_document_id === captured.parent_document_id && live.base_revision === captured.base_revision;
  };
  return Object.freeze({
    name: ports.name,
    alive: ports.alive,
    current,
    async atRisk() { atRisk = true; const result = await ports.atRisk(); atRisk = result; return result; },
    async save(signal?: AbortSignal) {
      signal?.throwIfAborted();
      const alive = () => !signal?.aborted && ports.alive();
      return ports.save(async () => alive() && await current() && alive(), alive, captured.base_revision);
    },
  });
}

/** 📤️ Hands off only after the captured document still owns the export. */
export async function deliverSupersedeArchiveV1(current:()=>Promise<boolean>,alive:()=>boolean,signal:AbortSignal,deliver:()=>void):Promise<void> {
  signal.throwIfAborted();
  if(!await current()||!alive())throw new Error("document-backbone.archive-owner-retired");
  signal.throwIfAborted();
  deliver();
}
