import type { NaturalSourceIngressV1 } from "../../../../🧱️elements/🔌️PluginRuntime/📚️natural-source/🟦️.ts";

export type { NaturalSourceIngressV1 };

type Entry = { order?: number; start: () => void };
type Queue = { running: boolean; pending: Entry[] };

/** 🚦️ Holds command ingress separately from individual actor turns. */
export function createWgpuCommandIngressV1(capacity = 256) {
  const queues = new Map<string, Queue>();
  const pump = (actor: string, queue: Queue): void => {
    if (queue.running) return;
    const next = queue.pending.shift();
    if (!next) { if (queues.get(actor) === queue) queues.delete(actor); return; }
    queue.running = true; next.start();
  };
  return <T>(actor: string, work: () => Promise<T>, order?: number): Promise<T> => new Promise((resolve, reject) => {
    let queue = queues.get(actor);
    if (!queue) { queue = { running: false, pending: [] }; queues.set(actor, queue); }
    if (queue.pending.length >= capacity) { reject(new Error("wgpu-command-ingress.queue-full")); return; }
    const own = queue;
    const entry: Entry = { order, start: () => { void Promise.resolve().then(work).then(resolve, reject).finally(() => { own.running = false; pump(actor, own); }); } };
    const before = order === undefined ? -1 : queue.pending.findIndex(item => item.order !== undefined && item.order > order);
    if (before < 0) queue.pending.push(entry); else queue.pending.splice(before, 0, entry);
    pump(actor, queue);
  });
}

const watchers = new Map<string, Set<(ingress: NaturalSourceIngressV1) => void>>();
/** 👀️ Observes ingress returned by every turn of the actor while a source is held. */
export function watchWgpuNaturalIngressV1(actor: string, observe: (ingress: NaturalSourceIngressV1) => void): () => void {
  const set = watchers.get(actor) ?? new Set();
  watchers.set(actor, set.add(observe));
  return () => { set.delete(observe); if (!set.size && watchers.get(actor) === set) watchers.delete(actor); };
}
/** 📨️ Retains a turn receipt for its active natural-source owner. */
export function reportWgpuNaturalIngressV1(actor: string, ingress: NaturalSourceIngressV1): void {
  for (const observe of watchers.get(actor) ?? []) observe(ingress);
}

/** 🔒️ The WGPU instance command-ingress lane. */
export const serializeWgpuCommandIngressV1 = createWgpuCommandIngressV1();
