import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { prepareWorkerOrderedTransportV1, prepareWorkerViewOrderV1 } from "./bim-worker-view-order-stage.ts";

function compileDispatch(worker: string) {
  const from = worker.indexOf('case "browser-actor-view-state":');
  const until = worker.indexOf('case "browser-actor-ui-patch-result":', from);
  expect(from).toBeGreaterThan(-1);
  expect(until).toBeGreaterThan(from);
  return new Function("parseBrowserActorViewStateRequest", "artifactState",
    "return request => { switch (request.kind) { " + worker.slice(from, until) + " } }");
}

test("the staged Worker admits only a newer roster from the same document opening", async () => {
  const stage = await prepareWorkerViewOrderV1();
  const worker = stage.files.find(file => file.path.endsWith("👷️worker/🟦️.ts"))!.source;
  const compiled = compileDispatch(worker);
  const calls: string[] = [];
  const state = {
    openClientInstanceId: "current",
    closed: false,
    docAbort: new AbortController(),
    browserActorViewState: null as { name: string } | null,
    browserActorViewRevision: null as string | null,
    browserActorReservation: { refreshHostView() { calls.push(state.browserActorViewRevision!); } },
  };
  const lookup = (documentId: string, spaceId: string) => documentId === "building" && spaceId === "space" ? state : undefined;
  const receive = compiled((value: unknown) => value, lookup);
  using db = new Database(":memory:");
  const oracle = db.query<{ action: string }, [string, string, string, string | null, string, string | null]>(`
    select case
      when ?1 <> ?2 or ?3 <> 'building' then 'ignore'
      when ?4 is null then 'refresh'
      when length(?5) < length(?4) or (length(?5) = length(?4) and ?5 < ?4) then 'ignore'
      when ?5 = ?4 and ?6 = 'same' then 'ignore'
      when ?5 = ?4 then 'conflict'
      else 'refresh'
    end as action
  `);
  for (const [viewRevision, name, clientInstanceId, documentId] of [
    ["9", "primary", "current", "building"],
    ["10", "upper", "old-opening", "building"],
    ["10", "upper", "current", "different"],
    ["8", "stale", "current", "building"],
    ["9", "primary", "current", "building"],
    ["9", "conflict", "current", "building"],
    ["10", "upper", "current", "building"],
    ["18446744073709551615", "upper", "current", "building"],
  ]) {
    const expected = oracle.get(clientInstanceId!, state.openClientInstanceId, documentId!, state.browserActorViewRevision, viewRevision!, state.browserActorViewState?.name === name ? "same" : null)!.action;
    const before = { view: state.browserActorViewState, revision: state.browserActorViewRevision, calls: calls.length };
    const request = { kind: "browser-actor-view-state", scope: { documentId, spaceId: "space" }, clientInstanceId, viewRevision, viewState: { name } };
    receive(request);
    if (expected === "refresh") {
      expect(state.browserActorViewRevision).toBe(viewRevision!);
      expect(state.browserActorViewState).toBe(request.viewState as { name: string });
      expect(calls.length).toBe(before.calls + 1);
    } else {
      expect(state.browserActorViewRevision).toBe(before.revision);
      expect(state.browserActorViewState).toBe(before.view);
      expect(calls.length).toBe(before.calls);
    }
  }
  const late = { kind: "browser-actor-view-state", scope: { documentId: "building", spaceId: "space" }, clientInstanceId: "current", viewRevision: "18446744073709551615", viewState: { name: "closed" } };
  state.closed = true;
  expect(() => receive(late)).not.toThrow();
  state.closed = false;
  state.docAbort.abort();
  expect(() => receive(late)).not.toThrow();
  expect(state.browserActorViewState?.name).toBe("upper");
});

test("lifecycle initializes and clears view state and its revision together", async () => {
  const stage = await prepareWorkerViewOrderV1();
  expect(stage.files).toHaveLength(4);
  const init = stage.files.find(file => file.path.includes("♻️artifact-lifecycle"))!.source;
  const close = stage.files.find(file => file.path.includes("🛑️session-teardown"))!.source;
  expect(init).toMatch(/browserActorViewState:\s*null,\s*browserActorViewRevision:\s*null/u);
  expect(close).toMatch(/state\.browserActorViewState = null;\s*state\.browserActorViewRevision = null;/u);
  for (const file of stage.files) {
    expect(() => new Bun.Transpiler({ loader: "ts" }).transformSync(file.source)).not.toThrow();
  }
});

test("the exact wire parser and Worker together reject invalid and delayed updates", async () => {
  const stage = await prepareWorkerOrderedTransportV1();
  expect(stage.files).toHaveLength(8);
  const parser = stage.files.find(file => file.path.startsWith("🧰️framework/🔨️modules/") && file.path.endsWith("🪟️view-context/🟦️.ts"))!;
  const importPath = "../../🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts";
  const runtimePath = pathToFileURL(join(stage.root, parser.path, "..", importPath)).href;
  const js = new Bun.Transpiler({ loader: "ts" }).transformSync(parser.source.replace(importPath, runtimePath));
  const { parseBrowserActorViewStateRequest } = await import("data:text/javascript;base64," + Buffer.from(js).toString("base64"));
  const fixture = JSON.parse(stage.files.find(file => file.path.includes("🪟️host-opening-context"))!.source).valid;
  let refreshed = 0;
  const state = {
    openClientInstanceId: fixture.clientInstanceId, closed: false, docAbort: new AbortController(),
    browserActorViewState: null as { windowId: string } | null,
    browserActorViewRevision: null as string | null,
    browserActorReservation: { refreshHostView() { refreshed++; } },
  };
  const worker = stage.files.find(file => file.path.endsWith("👷️worker/🟦️.ts"))!;
  const priorWorker = await Bun.file(join(stage.root, worker.path)).bytes();
  expect(Bun.SHA256.hash(priorWorker, "hex")).toBe(worker.before);
  const priorParser = await import(pathToFileURL(join(stage.root, parser.path)).href);
  const { viewRevision: _revision, ...priorRequest } = fixture;
  const baseline = { ...state, browserActorReservation: { refreshHostView() {} } };
  const priorReceive = compileDispatch(new TextDecoder().decode(priorWorker))(priorParser.parseBrowserActorViewStateRequest, () => baseline);
  priorReceive({ ...priorRequest, viewState: { ...fixture.viewState, windowId: "right" } });
  priorReceive(priorRequest);
  expect(baseline.browserActorViewState?.windowId).toBe("left");
  const receive = compileDispatch(worker.source)(parseBrowserActorViewStateRequest, () => state);
  receive({ ...fixture, viewRevision: "9" });
  receive({ ...fixture, viewRevision: "10", viewState: { ...fixture.viewState, windowId: "right" } });
  receive({ ...fixture, viewRevision: "9" });
  expect(() => receive({ ...fixture, viewRevision: "18446744073709551616" })).toThrow();
  expect(() => receive({ ...fixture, viewRevision: undefined })).toThrow();
  expect(state.browserActorViewState?.windowId).toBe("right");
  expect(state.browserActorViewRevision).toBe("10");
  expect(refreshed).toBe(2);
});
