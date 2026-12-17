/** 🪟️ Exercises exact guarded tree-window owner code with a real prepared selection gate. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { createTreeRangeCommitGate } from "../../../../../../../.cache/drtx/tree/🧰️framework/🔨️modules/🖱️ui/🎬️action/🌳️tree-range/🟦️.ts";

const stage = Bun.argv[2] ?? ".cache/drex";
const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
const { bases } = await Bun.file(stage + "/stage.json").json();
const original = await Bun.file(owner).text();
const proposed = await Bun.file(stage + "/tree/" + owner).text();
assert.equal(new Bun.CryptoHasher("sha256").update(original).digest("hex"), bases[owner]);
const transpile = source => new Bun.Transpiler({ loader: "ts" }).transformSync(source);
const cut = (source, begin, end) => {
  const offset = source.indexOf(begin);
  const limit = source.indexOf(end, offset + begin.length);
  assert(offset >= 0 && limit > offset, [begin, end].join("…"));
  return source.slice(offset, limit);
};
function mount(source) {
  const code = [
    cut(source, "export const TREE_WINDOW_REPORT_DEBOUNCE_MS", "/** 🪟️ Rows a container"),
    cut(source, "export const TREE_WINDOW_DEFAULT_ROWS", "/** 🪟️ One panel body's"),
    cut(source, "export function createTreeWindowSchedulerV1", "/**\n * 🚧️ Whether one window path"),
    cut(source, "function treeWindowSendableIdentifierV1", "/** 🪟️ What `ShellHost`"),
    cut(source, "export function createTreeWindowContextV1", "/** 🪟️ The one line"),
  ].join("\n").replaceAll("export ", "");
  return new Function("TREE_WINDOW_BODY_NODE_BUDGET", "WINDOW_RESOURCE", transpile(code) +
    "\nreturn { createTreeWindowSchedulerV1, createTreeWindowContextV1 };")(4096, { prefix: "windowResource:" });
}
const live = mount(original), candidate = mount(proposed);
const make = host => {
  const refreshed = [];
  const scheduler = host.createTreeWindowSchedulerV1({ refresh: key => refreshed.push(key), setTimer: callback => callback, clearTimer: () => undefined });
  return { scheduler, refreshed };
};
const prior = make(live), next = make(candidate);
const fixture = { body: "drawing-layers", count: 140, closed: 70, viewLimit: 128 };
for (const { scheduler } of [prior, next]) {
  for (let i = 0; i < fixture.count; i++) scheduler.setOpen(fixture.body, "root␟row-" + i, i % 2 === 0);
  scheduler.settled(fixture.body);
}
assert.deepEqual(next.refreshed, prior.refreshed);
assert.deepEqual(next.scheduler.viewStateFields(), prior.scheduler.viewStateFields());
const first = next.scheduler.captureExpansion(fixture.body);
assert(Object.isFrozen(first) && Object.isFrozen(first.open));
assert.deepEqual(first.open, next.scheduler.openStatesFor(fixture.body));
const db = new Database(":memory:");
try {
  assert.deepEqual(db.query("select count(*) as count, sum(case when value = 0 then 1 else 0 end) as closed from json_each(?)").get(JSON.stringify(first.open)), { count: fixture.count, closed: fixture.closed });
} finally { db.close(); }
assert.equal(next.scheduler.viewStateFields().treeWindows.length, fixture.viewLimit);
const get = () => next.scheduler.captureExpansion(fixture.body);
const measured = [{ nodeKey: "root␟row-0", offset: 0, rows: 8 }];
next.scheduler.reportWindows(fixture.body, measured, 12);
next.scheduler.reportWindows(fixture.body, [{ ...measured[0], offset: 100 }], 12);
assert.equal(get().revision, first.revision, "scrolling already observed groups cannot change the expansion cut");
next.scheduler.setOpen(fixture.body, "root␟row-0", true);
assert.equal(get().revision, first.revision, "an unchanged disclosure is the same cut");
next.scheduler.setOpen("another-body", "root␟row-0", false);
assert.equal(get().revision, first.revision, "a different body owns its own cut");
next.scheduler.setOpen(fixture.body, "root␟row-0", false);
assert.equal(first.open["root␟row-0"], true);
const closed = get();
if (next.scheduler.expansionRevisionFor) assert.equal(next.scheduler.expansionRevisionFor(fixture.body), closed.revision);
assert(closed.revision > first.revision);
assert.equal(closed.open["root␟row-0"], false);
next.scheduler.reportWindows(fixture.body, [{ nodeKey: "root␟new-open", offset: 0, rows: 6 }], 12);
const discovered = get();
assert(discovered.revision > closed.revision);
assert.equal(discovered.open["root␟new-open"], true);

const context = candidate.createTreeWindowContextV1(fixture.body, next.scheduler);
assert.deepEqual(context.captureExpansion(), discovered);
const gate = createTreeRangeCommitGate();
const scope = { activation: "drawing@2", bodyKey: fixture.body, treeKey: "layers", documentRevision: "revision-8", expansionRevision: discovered.revision, selectionRevision: 4 };
const issue = gate.prepare(scope, "row-1", "row-192", discovered.open);
const result = { version: issue.version, requestId: issue.requestId, scope: issue.scope, kind: "ready", targetCount: 192, candidate: "exact-guest-candidate" };
next.scheduler.reset();
const empty = context.captureExpansion();
assert(empty.revision > discovered.revision);
assert.deepEqual(empty.open, {});
assert.equal(gate.ready(result, { ...scope, expansionRevision: empty.revision }), undefined);
assert.equal(gate.ready(result, scope), undefined);

const shellPath = Object.keys(bases).find(file => file.includes("/🧩️shell-core-state/"));
const shell = await Bun.file(stage + "/tree/" + shellPath).text();
const owned = cut(shell, "  const treeWindowHost = useMemo", "  const windowTreeContextsRef =");
const hostPorts = new Function("useMemo", "treeWindowSchedulerRef", "sessionRef", "parsePanelState", "spawnedPanelBodyKeyV1", "setTreeWindowGeneration",
  transpile(owned) + "\nreturn { treeWindowHost, panelTreeWindowHost };");
const session = { current: { viewState: { activeSpawnedId: "first" } } };
const channel = hostPorts(make => make(), { current: next.scheduler }, session, value => value, (instance, body) => instance === null ? body : instance + "::" + body, () => undefined);
const panel = candidate.createTreeWindowContextV1(fixture.body, channel.panelTreeWindowHost);
panel.setOpen("root␟group", false);
const firstPanelRevision = channel.panelTreeWindowHost.expansionRevisionFor?.(fixture.body);
if (firstPanelRevision !== undefined) assert.equal(firstPanelRevision, panel.captureExpansion().revision);
assert.deepEqual(panel.captureExpansion().open, { "root␟group": false });
session.current.viewState.activeSpawnedId = "second";
assert.deepEqual(panel.captureExpansion().open, {});
panel.setOpen("root␟group", true);
if (firstPanelRevision !== undefined) {
  assert.notEqual(channel.panelTreeWindowHost.expansionRevisionFor(fixture.body), firstPanelRevision);
  assert.equal(channel.panelTreeWindowHost.expansionRevisionFor(fixture.body), panel.captureExpansion().revision);
}
assert.deepEqual(panel.captureExpansion().open, { "root␟group": true });
assert.deepEqual(channel.treeWindowHost.captureExpansion(fixture.body).open, {});
session.current.viewState.activeSpawnedId = "first";
assert.deepEqual(panel.captureExpansion().open, { "root␟group": false });
console.log("An actual 140-entry body captured all folds beyond the 128-entry view cap; scheduling parity, scope, reset, and stale commit rejection passed.");
