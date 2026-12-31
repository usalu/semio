/** 🚪️ Per-window close admission keeps layout intact until its owner agrees. */
export type WindowCloseRequestV1 = (windowId: string) => boolean | void | Promise<boolean | void>;

/** 🪟️ Deduplicates pending requests for each mounted pane. */
export function createWindowCloseAdmissionV1(port: Readonly<{ request?: WindowCloseRequestV1; commit: (windowId: string) => void; report: (error: unknown) => void }>) {
  const pending = new Map<string, Promise<void>>();
  let live = true;
  return {
    close(windowId: string): Promise<void> {
      if (!live) return Promise.resolve();
      const held = pending.get(windowId);
      if (held !== undefined) return held;
      const current = () => live && pending.get(windowId) === work;
      const work = Promise.resolve().then(async () => {
        if (!current()) return;
        try {
          const decision = await port.request?.(windowId);
          if (current() && decision !== false) port.commit(windowId);
        } catch (error) {
          if (current()) port.report(error);
        }
      }).finally(() => { if (current()) pending.delete(windowId); });
      pending.set(windowId, work);
      return work;
    },
    retainMounted(mounted: ReadonlySet<string>) {
      for (const id of pending.keys()) if (!mounted.has(id)) pending.delete(id);
    },
    dispose() { live = false; pending.clear(); },
  };
}
