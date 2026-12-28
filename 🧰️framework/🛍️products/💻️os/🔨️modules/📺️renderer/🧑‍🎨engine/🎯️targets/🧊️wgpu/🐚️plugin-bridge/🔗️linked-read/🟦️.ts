import { createLinkedReadServer, isLinkedReadEffect, type LinkedReadPort } from "../../../../🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/linked-read-effect.ts";

type Owner = Readonly<{ serve(instanceId: number, effect: { readonly val?: unknown }): void }>;
export type WgpuLinkedProgramV1 = Readonly<{ pluginId: string; appId: string; instanceId: number }>;
const programs = new Map<number, WgpuLinkedProgramV1>();
export const wgpuLinkedProgramsV1 = (): readonly WgpuLinkedProgramV1[] => [...programs.values()];
export const wgpuLinkedProgramCurrentV1 = (program: WgpuLinkedProgramV1): boolean => programs.get(program.instanceId) === program;
const instances = new Map<number, Owner>();

/** 🔗️ Lends the shared linked-read server to exactly the instances owned by one WGPU plugin handle. */
export function createWgpuLinkedReadsV1<Response>(pluginId: string, port: LinkedReadPort<Response>) {
  const server = createLinkedReadServer(port), owned = new Set<number>();
  let disposed = false;
  const retire = (instanceId: number): void => {
    if (!owned.delete(instanceId)) return;
    if (instances.get(instanceId) === server) { instances.delete(instanceId); programs.delete(instanceId); }
    server.retire(instanceId);
  };
  return {
    admit(instanceId: number, owner: string, appId: string): void {
      if (disposed || owner !== pluginId || !appId || !Number.isSafeInteger(instanceId) || instanceId < 0 || instances.has(instanceId)) throw new Error("link-read.instance-owner-invalid");
      owned.add(instanceId);
      instances.set(instanceId, server);
      programs.set(instanceId, { pluginId, appId, instanceId });
    },
    retire,
    dispose(): void { disposed = true; for (const id of owned) retire(id); },
  };
}

/** 📮️ Routes a linked-read effect only through its admitted instance's completion door. */
export function offerWgpuLinkedRead(instanceId: number, effect: { readonly tag?: string; readonly val?: unknown }): boolean {
  if (!isLinkedReadEffect(effect)) return false;
  instances.get(instanceId)?.serve(instanceId, effect);
  return true;
}
