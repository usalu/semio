import { PLUGIN_MODULE_WORKER_CAPABILITY_V1 } from "@semio-tech/framework/plugin-module/hub-source/schema";

/** 👷️ The message that asks a controlling worker whether it serves verified plugin modules. */
export const PLUGIN_WORKER_CAPABILITY_V1 = PLUGIN_MODULE_WORKER_CAPABILITY_V1;

export type PluginWorkerContainerV1 = Readonly<{
 controller: unknown;
 ready: Promise<unknown>;
 getRegistration(url?: string): Promise<unknown>;
 register(url: string, options: Readonly<{ type: "module"; scope: string }>): Promise<unknown>;
 addEventListener(type: "controllerchange", listener: () => void): void;
 removeEventListener(type: "controllerchange", listener: () => void): void;
}>;

type PluginWorkerRegistrationV1 = Readonly<{ active: unknown }>;

/** 🔎️ Confirms the currently controlling worker owns the plugin-module route without replacing another root worker. */
export async function supportsPluginWorkerV1(controller: unknown, timeout = 1000): Promise<boolean> {
 if (!controller || typeof (controller as { postMessage?: unknown }).postMessage !== "function" || timeout <= 0) return false;
 return await new Promise<boolean>(resolve => {
  const channel = new MessageChannel();
  let settled = false;
  const finish = (supported: boolean): void => { if (settled) return; settled = true; clearTimeout(timer); channel.port1.onmessage = null; channel.port1.close(); channel.port2.close(); resolve(supported); };
  const timer = setTimeout(() => finish(false), timeout);
  channel.port1.onmessage = event => finish(event.data === true);
  try { (controller as { postMessage(message: string, transfer: Transferable[]): void }).postMessage(PLUGIN_WORKER_CAPABILITY_V1, [channel.port2]); } catch { finish(false); }
 });
}

/** 🧭️ Admits the exact active controlling worker and its verified plugin-module capability within one deadline. */
export async function requirePluginStoreControllerV1(store: PluginWorkerContainerV1, url: string, deadline = 10000): Promise<Readonly<{ registration: PluginWorkerRegistrationV1; controller: unknown }>> {
 if (!Number.isFinite(deadline) || deadline <= 0) throw new Error("plugin module worker admission timed out");
 const until = Date.now() + deadline;
 const remaining = () => Math.max(0, until - Date.now());
 const bounded = async <T>(work: Promise<T>): Promise<T> => {
  const time = remaining();
  if (!time) throw new Error("plugin module worker admission timed out");
  let timer: ReturnType<typeof setTimeout> | undefined;
  try { return await Promise.race([work, new Promise<never>((_, reject) => { timer = setTimeout(() => reject(new Error("plugin module worker admission timed out")), time); })]); }
  finally { if (timer !== undefined) clearTimeout(timer); }
 };
 if (typeof store.getRegistration !== "function") throw new Error("plugin module worker registration lookup is unavailable");
 const prior = await bounded(store.getRegistration("/"));
 if (!prior && store.controller) throw new Error("the controlling service worker is outside the root registration");
 const value = prior ?? await bounded(store.register(url, { type: "module", scope: "/" }));
 if (!value || typeof value !== "object" || !("active" in value)) throw new Error("invalid plugin module worker registration");
 const registration = value as PluginWorkerRegistrationV1;
 await bounded(store.ready);
 if (!store.controller) await new Promise<void>((resolve, reject) => {
  let done = false;
  const finish = (error?: Error) => { if (done) return; done = true; clearTimeout(timer); store.removeEventListener("controllerchange", changed); error ? reject(error) : resolve(); };
  const changed = () => { if (store.controller) finish(); };
  const timer = setTimeout(() => finish(new Error("plugin module worker admission timed out")), remaining());
  store.addEventListener("controllerchange", changed);
  changed();
 });
 const controller = store.controller;
 if (!controller || registration.active !== controller) throw new Error("the controlling service worker is not the active root worker");
 if (!await supportsPluginWorkerV1(controller, remaining())) throw new Error("the controlling service worker cannot serve verified plugin modules");
 const currentRegistration = await bounded(store.getRegistration("/"));
 if (currentRegistration !== registration || store.controller !== controller || registration.active !== controller) throw new Error("plugin module worker changed during admission");
 return { registration, controller };
}
