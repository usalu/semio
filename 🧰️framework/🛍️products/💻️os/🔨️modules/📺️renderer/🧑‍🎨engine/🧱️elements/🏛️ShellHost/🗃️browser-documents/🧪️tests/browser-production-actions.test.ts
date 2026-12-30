import { describe, expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { SupersedeGateV1, supersededForNewDocumentV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { browserDocumentActionNoticeV1, createBrowserDocumentActionsV1 } from "../production-actions.ts";
import fixture from "./browser-production-actions.json";

const turn = () => new Promise<void>((resolve) => setTimeout(resolve, 0));
function setup() {
  const events: string[] = [], signals: AbortSignal[] = [];
  let release: (() => void) | null = null;
  const documents = fixture.documents as never;
  const actions = createBrowserDocumentActionsV1({
    owner: () => fixture.owner, path: () => fixture.path, documents: () => documents,
    documentPath: (document) => document.target,
    open: async (document, signal) => { events.push(`open:${document.documentId}`); signals.push(signal); if (document.documentId === "one") await new Promise<void>((done) => { release = done; }); events.push(signal.aborted ? "cancelled" : "published"); },
    create: async () => { events.push("new"); }, show: () => events.push("show"), missing: () => events.push("missing"),
    schedule: (run) => run(), failed: () => events.push("failed"),
  });
  return { actions, events, signals, finish: () => release?.(), documents: fixture.documents };
}

describe("browser production document actions", () => {
  for (const sample of fixture.notices) test(`notice ${sample.kind} in ${sample.locale}`, () => { expect(browserDocumentActionNoticeV1(sample.kind as "missing" | "failed", sample.locale)).toBe(sample.expected); });
  test("SQLite independently selects the same exact owner and folder", () => {
    using database = new Database(":memory:");
    const query = database.query<{ id: string }, [string, string, string, string]>(`select json_extract(value,'$.documentId') as id from json_each(?1)
      where json_extract(value,'$.surface.pluginId') = ?2 and json_extract(value,'$.surface.appId') = ?3 and json_extract(value,'$.target') = ?4`);
    expect(query.all(JSON.stringify(fixture.documents), fixture.owner.pluginId, fixture.owner.appId, fixture.path).map(row=>row.id)).toEqual(["one"]);
  });
  test("opens the exact kept entry in-page and serializes cancellation before New", async () => {
    const {actions,events,signals,finish}=setup();
    expect(actions.openRecent("one")).toBe(true); await turn(); expect(events).toEqual(["open:one"]);
    actions.create(); expect(signals[0]?.aborted).toBe(true); expect(events).toEqual(["open:one"]);
    finish(); await turn(); expect(events).toEqual(["open:one","cancelled","new"]); actions.retire();
  });
  test("unknown, wrong-path and foreign documents never open or reload", async () => {
    const {actions,events}=setup();
    for (const id of ["missing","two","foreign"]) expect(actions.openRecent(id)).toBe(true);
    await turn(); expect(events).toEqual(["missing","show","missing","show","missing","show"]); actions.retire();
  });
  test("uses the current browser folder only when it has no competing catalog identity", async () => {
    const events: string[] = [];
    const actions = createBrowserDocumentActionsV1({
      owner: () => fixture.owner, path: () => fixture.path, documents: () => fixture.documents as never,
      documentPath: (document) => document.target, open: async () => { events.push("open"); },
      create: async () => {}, show: () => events.push("show"), missing: () => events.push("missing"),
      failed: () => events.push("failed"), schedule: (run) => run(),
      remember: (id, owner, path) => {
        expect(owner).toEqual(fixture.owner);
        expect(path).toBe(fixture.path);
        events.push("remember:" + id);
      },
    });
    for (const { id, reload } of fixture.rawRecent) expect(actions.openRecent(id)).toBe(!reload);
    await turn();
    expect(events).toEqual(["remember:folder-only", "missing", "show", "missing", "show"]);
    actions.retire();
  });
  test("a browser folder change invalidates a queued recent action", async () => {
    const events: string[] = [];
    let path = fixture.path, release = () => {};
    const gate = new Promise<void>((done) => { release = done; });
    const actions = createBrowserDocumentActionsV1({
      owner: () => fixture.owner, path: () => path, documents: () => fixture.documents as never,
      documentPath: (document) => document.target, open: async () => { events.push("open"); },
      create: async () => {}, show: () => {}, missing: () => {}, failed: () => events.push("failed"),
      schedule: async (run) => { await gate; await run(); },
    });
    actions.openRecent("one");
    await turn(); path = "/@browser/replacement"; release(); await turn();
    expect(events).toEqual([]);
    actions.retire();
  });
  test("a missing selection cancels a preceding open", async () => {
    const {actions,events,signals,finish}=setup(); actions.openRecent("one"); await turn(); actions.openRecent("missing");
    expect(signals[0]?.aborted).toBe(true); finish(); await turn(); expect(events).toEqual(["open:one","missing","show","cancelled"]); actions.retire();
  });
  test("an owner replaced while a gesture is queued never opens", async () => {
    let owner = { ...fixture.owner }, release = () => {}; const events: string[] = [];
    const gate = new Promise<void>((done) => { release = done; });
    const actions = createBrowserDocumentActionsV1({ owner:()=>owner, path:()=>fixture.path, documents:()=>fixture.documents as never,
      documentPath:(document)=>document.target, open:async()=>{events.push("open");}, create:async()=>{}, show:()=>{}, missing:()=>{}, failed:()=>events.push("failed"),
      schedule:async(run)=>{await gate;await run();} });
    actions.openRecent("one"); await turn(); owner = { ...owner, instanceId: owner.instanceId + 1 }; release(); await turn();
    expect(events).toEqual([]); actions.retire();
  });
  test("unexpected transfer errors are reported without claiming publication", async () => {
    const events: string[] = [];
    const actions = createBrowserDocumentActionsV1({ owner:()=>fixture.owner, path:()=>fixture.path, documents:()=>fixture.documents as never,
      documentPath:(document)=>document.target, open:async()=>{throw new Error("refused");}, create:async()=>{}, show:()=>{}, missing:()=>{}, failed:()=>events.push("failed"), schedule:(run)=>run() });
    expect(actions.openRecent("one")).toBe(true); await turn(); expect(events).toEqual(["failed"]); actions.retire();
  });
  test("aborting New dismisses its prompt and a later replacement still asks", async () => {
    const gate = new SupersedeGateV1(), controller = new AbortController();
    gate.connect({ capture: () => ({ name: "Drawing", alive: () => true, current: () => true, atRisk: async () => true, save: async () => "saved" }) });
    const first = supersededForNewDocumentV1(gate, () => 1, 1, controller.signal);
    await turn(); expect(gate.current()).not.toBeNull();
    controller.abort(); const result = await Promise.race([first, turn().then(() => null)]);
    if (result === null) gate.current()?.answer("cancel");
    expect(result).toBe(false); expect(gate.current()).toBeNull();
    const second = supersededForNewDocumentV1(gate, () => 1, 1);
    await turn(); expect(gate.current()).not.toBeNull();
    gate.current()!.answer("cancel"); expect(await second).toBe(false);
  });
  for (const ending of ["superseded", "retired"] as const) test(`a pending creation is cancelled when ${ending}`, async () => {
    const events: string[] = [];
    let release = () => {}, held: AbortSignal | undefined;
    const actions = createBrowserDocumentActionsV1({ owner: () => fixture.owner, path: () => fixture.path, documents: () => fixture.documents as never,
      documentPath: (document) => document.target, open: async () => { events.push("opened"); },
      create: async (signal: AbortSignal) => { held = signal; await new Promise<void>((done) => { release = done; }); events.push(signal.aborted ? "cancelled" : "published"); },
      show: () => {}, missing: () => {}, failed: () => events.push("failed"), schedule: (run) => run() });
    actions.create(); await turn();
    if (ending === "retired") actions.retire(); else actions.openRecent("one");
    expect(held?.aborted).toBe(true);
    release(); await turn();
    expect(events).toEqual(ending === "retired" ? ["cancelled"] : ["cancelled", "opened"]);
    actions.retire();
  });
  test("retirement cancels a held open and queued work", async () => {
    const {actions,events,signals,finish}=setup(); actions.openRecent("one"); await turn(); actions.create(); actions.retire();
    expect(signals[0]?.aborted).toBe(true); finish(); await turn(); expect(events).toEqual(["open:one","cancelled"]);
  });
  test("a catalogue entry changed while queued cannot open", async () => {
    const events: string[] = [];
    let documents = fixture.documents, release = () => {};
    const gate = new Promise<void>((done) => { release = done; });
    const actions = createBrowserDocumentActionsV1({
      owner: () => fixture.owner, path: () => fixture.path, documents: () => documents as never,
      documentPath: (document) => document.target, open: async () => { events.push("open"); },
      create: async () => {}, show: () => events.push("show"), missing: () => events.push("missing"),
      failed: () => events.push("failed"), schedule: async (run) => { await gate; await run(); },
    });
    actions.openRecent("one");
    await turn();
    documents = documents.map((document) => document.documentId === "one" ? { ...document, admittedAtMs: fixture.queuedCatalogueRevision } : document);
    release();
    await turn();
    expect(events).toEqual(["missing", "show"]);
    actions.retire();
  });
  test("catalog opens the exact current entry and refuses stale records", async () => {
    const {actions,events,finish,documents}=setup();
    actions.openDocument({ ...documents[0]!, admittedAtMs: 99 } as never); expect(events).toEqual(["missing","show"]);
    actions.openDocument(documents[0] as never); await turn(); expect(events).toEqual(["missing","show","open:one"]); finish(); await turn(); actions.retire();
  });
});
