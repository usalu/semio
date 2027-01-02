import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";

const generated = new URL("./🗑️generated/", import.meta.url);
function frozen(layer: string, pin: string, suffix: string): string {
  const dir = new URL(layer + "/", generated);
  const bytes = readFileSync(new URL("review.json", dir));
  expect(Bun.SHA256.hash(bytes, "hex")).toBe(pin);
  const row = JSON.parse(bytes.toString()).changes.find((entry: { path: string }) => entry.path.endsWith(suffix));
  const content = readFileSync(new URL(row.after, dir));
  expect(Bun.SHA256.hash(content, "hex")).toBe(row.after);
  return content.toString();
}
const stage = (suffix: string) => frozen("bim-pane-close-phase-stage",
  "240c4ce6c3c7502432ae3244578f1f8c2b8b02525834322e36cc70cb273ab6e8", suffix);
const moduleUrl = (source: string) => "data:text/javascript;base64," +
  Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64");
const textUrl = () => moduleUrl(frozen("bim-pane-disabled-boundary-worker-turn",
  "d2888d8966694cceac763a44adf83ee8f486b317ca0b25a2d9671bab895e477c", "/pane-wire-text.ts"));
const lifetime = { activationGeneration: 1n, instanceId: 3, guestLifetime: 1n };
const fact = { lifetime, transitionSequence: 2n, paneEpoch: 1n, windowId: "plan", windowKindId: "outline", kind: "retired" } as const;

async function settlementModule() {
  const source = stage("/pane-lifecycle-settlement.ts").replace('"../🛤️poll-lanes/pane-wire-text.ts"', JSON.stringify(textUrl()));
  return import(moduleUrl(source));
}

test("coalesced close waits before crossing and retries only the post-terminal drain", async () => {
  const { PaneLifecycleSettlement } = await settlementModule();
  const child = {}, order: string[] = [];
  let release!: () => void;
  let post = 0;
  const settlement = new PaneLifecycleSettlement(child, () => true,
    async (_: object, input: unknown) => { order.push("guest"); return { input, outcome: "applied" }; },
    async () => { order.push("post"); if (++post === 1) throw Error("retry renderer"); },
    () => new Promise<void>(resolve => { order.push("pre"); release = resolve; }),
  );
  const first = settlement.settle(child, fact), duplicate = settlement.settle(child, fact);
  const both = Promise.allSettled([first, duplicate]);
  expect(order).toEqual(["pre"]);
  release();
  expect((await both).map(result => result.status)).toEqual(["rejected", "rejected"]);
  expect(order).toEqual(["pre", "guest", "post"]);
  await settlement.settle(child, fact);
  expect(order).toEqual(["pre", "guest", "post", "post"]);

  using db = new Database(":memory:");
  db.exec("CREATE TABLE phase (order_id INTEGER PRIMARY KEY, step TEXT); INSERT INTO phase VALUES (1,'pre'), (2,'guest'), (3,'post'), (4,'post')");
  expect(db.query("SELECT step FROM phase ORDER BY order_id").all().map(row => (row as { step: string }).step)).toEqual(order);
});

test("cancelled or foreign pre-close work cannot cross into the guest", async () => {
  const { PaneLifecycleSettlement } = await settlementModule();
  const child = {};
  let entered = false, release!: () => void;
  const settlement = new PaneLifecycleSettlement(child, () => true,
    async () => { entered = true; }, async () => {}, () => new Promise<void>(resolve => { release = resolve; }));
  await expect(settlement.settle({}, fact)).rejects.toThrow("pane-lifecycle-owner-retired");
  await expect(settlement.settle(child, { ...fact, transitionSequence: 3n })).rejects.toThrow("pane-lifecycle-invalid-fact");
  await expect(settlement.settle(child, { ...fact, windowId: "plan\x00" })).rejects.toThrow("pane-lifecycle-invalid-fact");
  const pending = settlement.settle(child, fact);
  const rejected = pending.then(() => null, error => error);
  settlement.close();
  release();
  expect((await rejected)?.message).toBe("pane-lifecycle-owner-retired");
  expect(entered).toBe(false);
});

test("conditional close port requires dedicated enqueue and preserves the exact handle in feedback", async () => {
  const original = stage("/pane-lifecycle.ts");
  expect(original).toContain("const PANE_LIFECYCLE_POLL_ENABLED = false;");
  const source = original.replace('"./pane-wire-text.ts"', JSON.stringify(textUrl()))
    .replace("const PANE_LIFECYCLE_POLL_ENABLED = false;", "const PANE_LIFECYCLE_POLL_ENABLED = true;");
  const { bindPaneLifecyclePoll } = await import(moduleUrl(source));
  const child = {}, control = {};
  const mount = { session: "s", sequence: 1, type: "mount", windowId: "plan", kind: "outline", incarnation: "old" };
  const closed = { ...mount, type: "close", sequence: 2 };
  const owner = { child, scope: { spaceId: "s", documentId: "d" }, clientInstanceId: "c", activationGeneration: "1", instanceId: 3, lifetime, mount };
  const trace: Array<[string, unknown]> = [];
  const lanes = {
    enqueueTurn: async () => { throw Error("ordinary lane called"); },
    invokePoll: async (_: unknown, events: [{ val: unknown }], _cold: unknown, check: () => void, _closing: boolean, turn: unknown) => {
      trace.push(["poll", turn]);
      check();
      return { status: { tag: "idle" }, paneLifecycleOutcome: { tag: "applied", val: events[0].val } };
    },
  };
  const patches = {
    driveTurnResult: async (value: unknown, _child: unknown, check: () => void, _a: unknown, _b: unknown, _c: unknown, observer: { settled(value: unknown): void }, turn: unknown) => {
      trace.push(["feedback", turn]);
      check();
      observer.settled(value);
      return 0;
    },
  };
  const blocked = bindPaneLifecyclePoll(owner, closed, lanes, patches, () => {}, undefined);
  const signal = new AbortController().signal;
  await expect(blocked.run(child, blocked.input, signal)).rejects.toThrow("pane-lifecycle-close-control-unavailable");
  expect(trace).toEqual([]);
  const port = bindPaneLifecyclePoll(owner, closed, lanes, patches, () => {}, async (work: (turn: object) => Promise<unknown>) => {
    trace.push(["enqueue", control]);
    return work(control);
  });
  await expect(port.run(child, port.input, signal)).resolves.toEqual({ input: fact, outcome: "applied" });
  expect(trace).toEqual([["enqueue", control], ["poll", control], ["feedback", control]]);
});

test("Worker injection fails closed without a real pre-close fence and controlled turn", () => {
  const wired = stage("/🧷️actor-reservation/🟦️.ts");
  expect(wired).toContain('prepare: async () => { throw Error("pane-lifecycle-pre-close-fence-unavailable"); }');
  expect(wired).toContain('enqueue: async () => { throw Error("pane-lifecycle-close-control-unavailable"); }');
  expect(wired).toContain('throw Error("pane-lifecycle-publication-drain-unavailable")');
  const owner = stage("/pane-lifecycle-owner.ts");
  expect(owner).toContain("this.closeControl.prepare(child,entry.mount,entry.transition,signal)");
  expect(owner).toContain("this.closeControl.enqueue(child,mount,transition,work)");
});
