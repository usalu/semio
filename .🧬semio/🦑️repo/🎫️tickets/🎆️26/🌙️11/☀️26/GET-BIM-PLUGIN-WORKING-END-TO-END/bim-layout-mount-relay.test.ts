import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { createCanvasLayoutTransactions } from "./bim-canvas-layout-transactions";
import { connectLayoutMountRelay, type LocalMountEvent } from "./bim-layout-mount-relay";
import type { MountTransition } from "./bim-mount-ingress";
import { MountReceiver } from "./bim-mount-receiver";
import { MountWorkerMailbox } from "./bim-mount-worker-mailbox";
import vectors from "./bim-layout-mount-relay.vectors.json";

/** 🧰️ Provides a synchronous layout source and controlled Worker acknowledgements. */
function setup(initial: LocalMountEvent[] = [], mayRetry?: (error: unknown) => boolean) {
  let listen: ((event: LocalMountEvent) => void) | undefined;
  const pending: { event: MountTransition; result: ReturnType<typeof Promise.withResolvers<MountTransition>> }[] = [];
  const failures: string[] = [];
  const relay = connectLayoutMountRelay({
    source: { snapshot: () => initial, subscribe: listener => { listen = listener; return () => { listen = undefined; }; } },
    activationSession: "actor-activation",
    issueIncarnation: (() => { let n = 0; return () => "worker-incarnation-" + ++n; })(),
    resolve: ({ windowId }) => ({ windowId: "wire-" + windowId, kind: windowId }),
    send(event, signal) {
      const result = Promise.withResolvers<MountTransition>();
      const abort = () => result.reject(signal.reason);
      signal.addEventListener("abort", abort, { once: true });
      void result.promise.then(() => signal.removeEventListener("abort", abort), () => signal.removeEventListener("abort", abort));
      pending.push({ event, result });
      return result.promise;
    },
    report: (windowId, error) => failures.push(windowId + ": " + (error as Error).message),
    mayRetry,
  });
  return { relay, emit: (event: LocalMountEvent) => listen?.(event), pending, failures };
}
const turn = () => new Promise(resolve => setImmediate(resolve));
const events = vectors.map(([windowId,type,incarnation,sequence]) => ({windowId,type,incarnation,sequence,session:"shell"} as LocalMountEvent));

test("the relay drains close before same-ID remount and keeps another pane responsive", async () => {
  const { relay, emit, pending, failures } = setup([events[0]!]);
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE transitions (window TEXT, type TEXT, sequence INTEGER)");
    expect(relay.current("plan","p1")).toBeNull();
    const first = pending.shift()!;
    first.result.resolve(first.event);
    await turn();
    expect(relay.current("plan","p1")).toEqual(first.event);
    emit(events[1]!);
    emit(events[2]!);
    emit(events[3]!);
    expect(relay.current("plan","p1")).toBeNull();
    expect(relay.current("plan","p2")).toBeNull();
    await turn();
    expect(pending.map(item => item.event.type).sort()).toEqual(["close","mount"]);
    const [closing, section] = pending.splice(0,2).sort((a,b) => a.event.windowId.localeCompare(b.event.windowId));
    section!.result.resolve(section!.event);
    await turn();
    expect(relay.current("section","s1")).toEqual(section!.event);
    expect(pending).toEqual([]);
    closing!.result.resolve(closing!.event);
    await turn();
    const remount = pending.shift()!;
    remount.result.resolve(remount.event);
    await turn();
    const emitted = [first, closing!, remount, section!].map(({event}) => [event.windowId,event.type,event.sequence]);
    for (const [window,type,,sequence] of vectors) db.run("INSERT INTO transitions VALUES (?,?,?)", ["wire-" + window, type, sequence]);
    expect(emitted).toEqual(db.query("SELECT window,type,sequence FROM transitions ORDER BY window,sequence").values());
    expect(relay.current("plan","p2")).toEqual(remount.event);
    expect(remount.event.incarnation).not.toBe(first.event.incarnation);
    expect(failures).toEqual([]);
  } finally { relay.dispose(); db.close(); }
});

test("a failed delivery retries the exact event without binding a newer pane early", async () => {
  const { relay, emit, pending, failures } = setup([events[0]!]);
  const lost = pending.shift()!;
  lost.result.reject(Error("lost acknowledgment"));
  await turn();
  emit(events[1]!);
  emit(events[2]!);
  expect(pending).toEqual([]);
  expect(failures).toEqual(["plan: lost acknowledgment"]);
  const retrying = relay.retry("plan");
  const retry = pending.shift()!;
  expect(retry.event).toEqual(lost.event);
  retry.result.resolve(retry.event);
  await turn();
  const close = pending.shift()!;
  expect(close.event.type).toBe("close");
  expect(relay.current("plan","p2")).toBeNull();
  relay.dispose();
  await retrying;
  expect(relay.current("plan","p2")).toBeNull();
});

test("a terminal owner rejection cannot be retried on the old relay", async () => {
  const { relay,emit,pending,failures } = setup([events[0]!], () => false);
  pending.shift()!.result.reject(Error("owner-invalid"));
  await turn();
  emit(events[1]!);
  emit(events[2]!);
  await relay.retry("plan");
  expect(failures).toEqual(["plan: owner-invalid"]);
  expect(relay.current("plan","p2")).toBeNull();
  expect(pending).toEqual([]);
  relay.dispose();
});

test("the committed same-ID close crosses the layout relay and exact Worker acknowledgement mailbox", async () => {
  const generated = new URL("./🗑️generated/",import.meta.url);
  const browser = new URL("bim-mount-browser-stage/",generated);
  const review = JSON.parse(readFileSync(new URL("review.json",browser),"utf8"));
  const row = review.changes.find(({path}: {path:string}) => path.endsWith("⌨️window-scope/mount.ts"));
  const exact = readFileSync(new URL(row.after,browser));
  expect(Bun.SHA256.hash(exact,"hex")).toBe(row.after);
  const transpiler = new Bun.Transpiler({loader:"ts"});
  const module = await import("data:text/javascript;base64," + Buffer.from(transpiler.transformSync(exact.toString())).toString("base64"));
  const source = module.createWindowMountEventsV1("layout");
  const layout = createCanvasLayoutTransactions<readonly string[]>(["plan"],ids => ids);
  const reconcile = () => source.reconcile(new Map(layout.read().map(id => [id,layout.owner(id)!.incarnation])));
  reconcile();
  const firstLocal = source.snapshot()[0];
  const mailbox = new MountWorkerMailbox();
  const worker = {};
  const settled = Promise.withResolvers<void>();
  const receiver = new MountReceiver("activation", () => settled.promise);
  const transfers: Array<MountTransition["type"]> = [];
  let incarnation = 0;
  const relay = connectLayoutMountRelay({
    source,
    activationSession: "activation",
    issueIncarnation: () => String(++incarnation),
    resolve: () => ({ windowId: "plan", kind: "plan" }),
    report: (_id,error) => { throw error; },
    send(transition,signal) {
      return mailbox.send(worker, {
        kind: "browser-actor-mount-transition", scope: {spaceId:"site",documentId:"bim"},
        clientInstanceId: "client", activationGeneration: "1", transition,
      }, message => {
        transfers.push(transition.type);
        void receiver.receive(transition).then(ack => mailbox.acknowledge(worker,{ ...message, kind: "browser-actor-mount-transition-ack", transition: ack }));
      }, () => true, signal);
    },
  });
  try {
    await turn();
    const first = relay.current("plan",firstLocal.incarnation)!;
    expect(receiver.paint(first,3)).toBe(true);
    expect(layout.close(layout.owner("plan")!, () => [])?.sequence).toBe(1);
    reconcile();
    layout.replace(["plan"]);
    reconcile();
    const replacement = source.snapshot()[0];
    await turn();
    expect(transfers).toEqual(["mount","close"]);
    expect(receiver.admits(first,3)).toBe(false);
    expect(relay.current("plan",replacement.incarnation)).toBeNull();
    settled.resolve();
    await turn();
    expect(transfers).toEqual(["mount","close","mount"]);
    expect(receiver.paint(first,3)).toBe(false);
    expect(receiver.paint(relay.current("plan",replacement.incarnation)!,3)).toBe(true);
  } finally { relay.dispose(); }
});

test("the exact staged Panel binds its disabled relay to the backed Worker activation", () => {
  const staging = new URL("./🗑️generated/bim-layout-mount-protocol-relay-stage/",import.meta.url);
  const bytes = readFileSync(new URL("review.json",staging));
  expect(Bun.SHA256.hash(bytes,"hex")).toBe("4d162ffa35ca081657c230ae9680df58357d0b3d8027e60e024e2c4926e734cb");
  const review = JSON.parse(bytes.toString());
  for (const row of review.changes) {
    const content = readFileSync(new URL(row.after,staging));
    expect(Bun.SHA256.hash(content,"hex")).toBe(row.after);
    if (row.path.endsWith("mount-relay.ts")) expect(content.toString()).toBe(
      readFileSync(new URL("./bim-layout-mount-relay.ts",import.meta.url),"utf8")
        .replace('"./bim-mount-ingress"','"./mount-ingress.ts"'));
    if (row.path.endsWith("📋️panel-hosting/🟦️.tsx")) {
      expect(content.toString()).toContain("const BROWSER_MOUNT_RELAY_ENABLED = false;");
      expect(content.toString()).toContain("const send = bindBrowserActorMount(currentDocumentRuntimeKey);");
      expect(content.toString()).toContain("source: windowMountEvents, activationSession: crypto.randomUUID()");
    }
  }
});
