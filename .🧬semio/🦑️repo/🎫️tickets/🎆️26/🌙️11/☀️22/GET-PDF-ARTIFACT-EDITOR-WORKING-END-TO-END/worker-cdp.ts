export type Lane = { on: (method: string, handler: (event: any) => void) => unknown; send: (method: string, params?: any) => Promise<any> };

/** 👷️ Observes page-owned workers before they run, resuming every attached target even if setup fails. */
export async function observeChildTargets(parent: Lane, observe: (lane: Lane) => Promise<void>, setups: Set<Promise<void>>, errors: string[]) {
  const children = new Map<string, { listeners: Map<string, ((event: any) => void)[]>; pending: Map<number, { resolve: (value: any) => void; reject: (error: Error) => void }>; next: number }>();
  parent.on("Target.receivedMessageFromTarget", event => {
    const child = children.get(event.sessionId);
    if (!child) return;
    const message = JSON.parse(event.message);
    if (message.id !== undefined) {
      const request = child.pending.get(message.id);
      child.pending.delete(message.id);
      if (message.error) request?.reject(new Error(message.error.message));
      else request?.resolve(message.result);
    } else for (const listener of child.listeners.get(message.method) ?? []) listener(message.params);
  });
  parent.on("Target.detachedFromTarget", event => {
    const child = children.get(event.sessionId);
    if (!child) return;
    for (const request of child.pending.values()) request.reject(new Error("worker target detached"));
    children.delete(event.sessionId);
  });
  parent.on("Target.attachedToTarget", event => {
    const child = { listeners: new Map<string, ((event: any) => void)[]>(), pending: new Map<number, { resolve: (value: any) => void; reject: (error: Error) => void }>(), next: 0 };
    children.set(event.sessionId, child);
    const lane: Lane = {
      on(method, listener) { child.listeners.set(method, [...(child.listeners.get(method) ?? []), listener]); },
      send(method, params = {}) {
        const id = ++child.next;
        return new Promise((resolve, reject) => {
          const timer = setTimeout(() => { child.pending.delete(id); reject(new Error(`${method} timed out`)); }, 10_000);
          child.pending.set(id, { resolve: value => { clearTimeout(timer); resolve(value); }, reject: error => { clearTimeout(timer); reject(error); } });
          void parent.send("Target.sendMessageToTarget", { sessionId: event.sessionId, message: JSON.stringify({ id, method, params }) }).catch(error => {
            clearTimeout(timer);
            child.pending.delete(id);
            reject(error);
          });
        });
      },
    };
    const setup = (async () => {
      try { if (event.targetInfo.type === "worker") await observe(lane); }
      catch (error) { errors.push(`worker setup: ${String(error)}`); }
      finally {
        try { await lane.send("Runtime.runIfWaitingForDebugger"); }
        catch (error) {
          errors.push(`worker resume: ${String(error)}`);
          try { await parent.send("Target.detachFromTarget", { sessionId: event.sessionId }); }
          catch (failure) { errors.push(`worker detach: ${String(failure)}`); }
        }
      }
    })();
    setups.add(setup);
    void setup.finally(() => setups.delete(setup));
  });
  await parent.send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: false });
  return { close: () => parent.send("Target.setAutoAttach", { autoAttach: false, waitForDebuggerOnStart: false, flatten: false }) };
}
