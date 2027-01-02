import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import schema from "./bim-pane-refresh-native-input.schema.json";
import vectors from "./bim-pane-refresh-native-input.vectors.json";

const dir = new URL("./🗑️generated/", import.meta.url);
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
type Row = { path: string; before: string | null; after: string };
function load(stage: string, pin: string) {
  const folder = new URL(stage + "/", dir);
  const bytes = readFileSync(new URL("review.json", folder));
  expect(sha(bytes)).toBe(pin);
  const review = JSON.parse(bytes.toString()) as { changes: Row[]; sourcePin?: string };
  function read(suffix: string) {
    const input = review.changes.find(row => row.path.endsWith(suffix))!;
    const object = readFileSync(new URL(input.after, folder));
    expect(sha(object), suffix).toBe(input.after);
    return object.toString();
  }
  return { review, read };
}

const native = load("bim-pane-native-refresh-reviewed-candidate", "b8f75322e32d7563a38d73510646a73639ee8347620d7c866fc55e84be8c2dae");
const poll = load("bim-pane-refresh-poll-stage", "4903e55ffa015a4b79991bf3b625090086faa2e1ba9a49d2caab8cfcb5b22431");
const make = new Bun.Transpiler({ loader: "ts" }).transformSync(poll.read("/🛤️poll-lanes/pane-refresh.ts"));
const { createPaneRefreshEvent } = await import("data:text/javascript;base64," + Buffer.from(make).toString("base64"));

test("the bounded worker event agrees with the exact native nested declaration and neutral identity model", () => {
  const db = new Database(":memory:");
  try {
    const check = db.query("SELECT ?1=3 AND ?2 BETWEEN 1 AND 9007199254740991 AND ?3=3 AND ?3=?4 AND ?5='plan' AND ?5=?6 AND length(?7) BETWEEN 1 AND 1024 AS valid");
    const lifetime = { activationGeneration: 0xffffffffffffffffn, instanceId: 3, guestLifetime: 7n };
    const owner = { activationGeneration: lifetime.activationGeneration.toString(), instanceId: 3, lifetime, paneEpoch: 3n,
      mount: { type: "mount", sequence: 3, windowId: "plan", kind: "plan", session: "actor", incarnation: "current" } };
    for (const row of vectors) {
      const request = { lifetime: { ...lifetime, instanceId: row.requestInstance }, transitionSequence: 3n, paneEpoch: BigInt(row.epoch),
        refreshId: BigInt(row.refresh), windowId: row.requestWindow, windowKindId: "plan" };
      const window = { tag: "surface-visible", val: { surface: { instance: row.surfaceInstance, surface: row.surfaceWindow }, bodyKey: row.body, viewState: new Uint8Array([1, 2, 3]) } };
      const expected = check.get(row.epoch, row.refresh, row.requestInstance, row.surfaceInstance, row.requestWindow, row.surfaceWindow, row.body);
      expect(expected, row.name).toEqual({ valid: Number(row.expected) });
      if (!row.expected) { expect(() => createPaneRefreshEvent(request, window, owner), row.name).toThrow(); continue; }
      const event = createPaneRefreshEvent(request, window, owner);
      expect(event.tag).toBe(schema.tag);
      expect(Object.keys(event.val).sort()).toEqual([...schema.exactFields.val].sort());
      expect(Object.keys(event.val.request).sort()).toEqual([...schema.exactFields.request].sort());
      expect(Object.keys(event.val.window).sort()).toEqual([...schema.exactFields.window].sort());
      expect([...event.val.window.viewState]).toEqual([1, 2, 3]);
    }
  } finally { db.close(); }
});

test("both native routes preserve the same pane-refresh event and reject missing scheduler custody", () => {
  const source = readFileSync(new URL("bim-candidate-source-1625.json", dir));
  const root = JSON.parse(source.toString()).root;
  expect(sha(source)).toBe(native.review.sourcePin);
  expect(native.review.changes).toHaveLength(43);
  for (const row of native.review.changes) {
    const bytes = readFileSync(new URL("bim-pane-native-refresh-reviewed-candidate/" + row.after, dir));
    expect(sha(bytes), row.path).toBe(row.after);
    if (row.before !== null) expect(sha(readFileSync(root + "/" + row.path)), row.path).toBe(row.before);
  }
  const wit = native.read("/📜️events.wit");
  expect(wit).toContain("request: pane-refresh-request");
  expect(wit).toContain("window: surface-visible-event");
  expect(wit).toContain("pane-refresh(pane-refresh-event)");
  const lift = native.read("/🎟️event-lift/🦀️.rs");
  expect(lift).toContain('"pane-refresh" => ev::Event::PaneRefresh(pane_refresh(val)?)');
  expect(lift).toContain(`MAX_PANE_VIEW_BYTES: usize = ${String(schema.bounds.viewStateMaximumBytes).replace(/(\d)(?=(\d{3})+$)/g, "$1_")}`);
  expect(lift).toContain("exact_pane_refresh_preserves_lifetime_scope_and_view");
  expect(lift.indexOf("length > MAX_PANE_VIEW_BYTES")).toBeLessThan(lift.indexOf("owned.try_reserve_exact(length)"));
  const dispatch = native.read("/📨️event-dispatch/🦀️.rs");
  expect(dispatch).toContain('return Err(reactor_close_fault("pane refresh has no authenticated scheduler owner").into());');
  expect(native.read("/🖥️host/🔁️poll/📥️events/🦀️.rs")).toContain('Event::PaneRefresh{request,window}=>fields!(index;"request"=>Self::PaneRequest(request),"window"=>Self::PaneWindow(window))');
  expect(native.read("/🧬️component-codec/🎟️retained-turn/🦀️.rs")).toContain('W::PaneRefresh(event)=>serde_json::json!({"tag":"pane-refresh"');
  expect(native.read("/🧬️wit-bridge/🪢️bridge/🦀️.rs")).toContain(".saturating_add(event.request.window_id.len()).saturating_add(event.request.window_kind_id.len())");
});
