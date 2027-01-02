import { MountIngress, type MountTransition } from "./bim-mount-ingress";

export type LocalMountEvent = Readonly<Omit<MountTransition, "kind">>;
export type LocalMountSource = Readonly<{
  snapshot(): readonly LocalMountEvent[];
  subscribe(listener: (event: LocalMountEvent) => void): () => void;
}>;
type Target = Readonly<{ windowId: string; kind: string }>;
type Step = Readonly<{ event: LocalMountEvent; target: Target }>;
type Slot = {
  sequence: number;
  mounted: Step | null;
  confirmed: Step | null;
  queue: Step[];
  running: Promise<void> | null;
  failed: boolean;
  invalid: boolean;
};
type Port = Readonly<{
  source: LocalMountSource;
  activationSession: string;
  issueIncarnation(): string;
  resolve(event: LocalMountEvent): Target | null;
  send(event: MountTransition, signal: AbortSignal): Promise<MountTransition>;
  report(windowId: string, error: unknown): void;
  changed?(): void;
  mayRetry?(error: unknown): boolean;
}>;

/** 🪢️ Relays the exact ordered layout transitions of a single Worker activation. */
export function connectLayoutMountRelay(port: Port) {
  const activation = new AbortController();
  const ingress = new MountIngress(port.activationSession, port.issueIncarnation, event => port.send(event, activation.signal));
  const slots = new Map<string, Slot>();
  const owners = new Map<string, string>();
  let localSession: string | null = null;

  const invalidate = (slot: Slot, windowId: string) => {
    slot.invalid = true;
    slot.confirmed = null;
    port.changed?.();
    port.report(windowId, Error("Layout transition order unconfirmed"));
  };
  const drain = (slot: Slot, windowId: string): Promise<void> => {
    if (slot.running) return slot.running;
    if (slot.failed || slot.invalid || activation.signal.aborted || slot.queue.length === 0) return Promise.resolve();
    const finished = Promise.withResolvers<void>();
    slot.running = finished.promise;
    const done = () => {
      slot.running = null;
      finished.resolve();
      void drain(slot, windowId);
    };
    void (async () => {
      while (!slot.invalid && !activation.signal.aborted && slot.queue.length !== 0) {
        const step = slot.queue[0]!;
        const target = step.target;
        try {
          if (ingress.hasPending(target.windowId)) await ingress.retry(target.windowId);
          else if (step.event.type === "mount") await ingress.mount(target.windowId, target.kind);
          else await ingress.close(target.windowId, async () => true);
        } catch (error) {
          slot.failed = true;
          if (!activation.signal.aborted) {
            if (port.mayRetry?.(error) === false) {
              slot.invalid = true;
              slot.confirmed = null;
              port.changed?.();
            }
            port.report(windowId, error);
          }
          return;
        }
        slot.queue.shift();
        slot.confirmed = step.event.type === "mount" ? step : null;
        if (step.event.type === "close" && !slot.queue.some(queued => queued.target.windowId === target.windowId)) {
          owners.delete(target.windowId);
        }
        if (!activation.signal.aborted && !slot.invalid) port.changed?.();
      }
    })().then(done, done);
    return finished.promise;
  };

  const observe = (event: LocalMountEvent) => {
    if (activation.signal.aborted) return;
    const { windowId, session, sequence, type, incarnation } = event;
    if (localSession !== null && localSession !== session) return;
    localSession = session;
    let slot = slots.get(windowId);
    if (slot?.invalid || slot && sequence <= slot.sequence) return;
    if (slot && sequence !== slot.sequence + 1) { invalidate(slot, windowId); return; }
    const target = type === "close" ? slot?.mounted?.target : port.resolve(event);
    if (!slot) {
      if (!target) return;
      slot = { sequence: sequence - 1, queue: [], mounted: null, confirmed: null, running: null, failed: false, invalid: false };
      slots.set(windowId, slot);
    }
    slot.sequence = sequence;
    const previous = slot.mounted;
    if (type === "close" && (!previous || previous.event.incarnation !== incarnation) || type === "mount" && previous) {
      invalidate(slot, windowId);
      return;
    }
    if (!target || owners.has(target.windowId) && owners.get(target.windowId) !== windowId) {
      invalidate(slot, windowId);
      return;
    }
    const step: Step = { event, target };
    owners.set(target.windowId, windowId);
    slot.mounted = type === "mount" ? step : null;
    slot.queue.push(step);
    port.changed?.();
    void drain(slot, windowId);
  };

  const unsubscribe = port.source.subscribe(observe);
  for (const event of port.source.snapshot()) observe(event);
  return {
    current(windowId: string, localIncarnation: string): MountTransition | null {
      const state = slots.get(windowId);
      if (!state || activation.signal.aborted || state.invalid) return null;
      const mounted = state.mounted;
      if (!mounted || state.confirmed !== mounted ||
          mounted.event.incarnation !== localIncarnation) return null;
      return ingress.current(mounted.target.windowId);
    },
    retry(windowId: string): Promise<void> {
      const slot = slots.get(windowId);
      if (!slot) return Promise.resolve();
      slot.failed = false;
      return drain(slot, windowId);
    },
    dispose() {
      activation.abort();
      unsubscribe();
      slots.clear();
      owners.clear();
    },
  };
}
