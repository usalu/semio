import { expect, test } from "bun:test";
import { updates } from "./ifc-earlier-private-label-shadow.ts";

test("aborted old open cannot terminate a newer worker", async () => {
  const workers: FakeWorker[] = [];
  class FakeWorker {
    onmessage: ((event: {data: unknown}) => void) | null = null;
    onerror = null;
    onmessageerror = null;
    terminated = false;
    constructor() { workers.push(this); }
    postMessage(_message: unknown): void {}
    terminate(): void { this.terminated = true; }
    reply(data: unknown): void { this.onmessage?.({data}); }
  }
  const prior = globalThis.Worker;
  Object.defineProperty(globalThis, "Worker", { value: FakeWorker, configurable: true, writable: true });
  try {
    const path = [...updates.keys()].find(value => value.endsWith("/edition.ts"));
    if (!path) throw new Error("EditionSession source missing");
    const { EditionSession } = await import(path);
    const session = new EditionSession("IFC4", new Blob(["fixture"]));
    const abort = new AbortController();
    const old = session.open({ signal: abort.signal }).catch(() => undefined);
    abort.abort(new Error("cancel A"));
    const next = session.open({}).catch(() => undefined);
    await old;
    expect(workers).toHaveLength(2);
    expect(workers[1]!.terminated).toBe(false);
    workers[1]!.reply({kind:"opened",preview:{entities:[],meshes:[],findings:[],limited:false},state:{revision:"0",canUndo:false,canRedo:false}});
    await next;
    session.close();
  } finally { Object.defineProperty(globalThis, "Worker", { value: prior, configurable: true, writable: true }); }
});
