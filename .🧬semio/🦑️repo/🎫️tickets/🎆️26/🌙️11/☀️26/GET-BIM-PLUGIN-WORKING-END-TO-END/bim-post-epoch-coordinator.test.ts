import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import vectors from "./bim-post-epoch-provenance.vectors.json";

const dir = new URL("./🗑️generated/", import.meta.url);
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
type Row = { path: string; after: string };
function read(stage: string, pin: string, suffix: string): string {
  const folder = new URL(stage + "/", dir);
  const review = readFileSync(new URL("review.json", folder));
  expect(sha(review)).toBe(pin);
  const { changes } = JSON.parse(review.toString()) as { changes: Row[] };
  const entry = changes.find(row => row.path.endsWith(suffix))!;
  const bytes = readFileSync(new URL(entry.after, folder));
  expect(sha(bytes)).toBe(entry.after);
  return bytes.toString();
}
const stage = "bim-post-epoch-coordinator-reviewed-stage";
const pin = "70f8d54866b3c127a0aee7ae63f8c56fff910de400dbba45066940913af2f346";
const compile = (source: string) => "data:text/javascript;base64," +
  Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64");
const root = JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json", dir), "utf8")).root;
const patch = pathToFileURL(root + "/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
const receipt = pathToFileURL(root + "/🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts").href;
const ledger = compile(read("bim-post-epoch-provenance-stage", "bef23e2ec6ce3d3c250382b16175d7315df2f1de4630069bfe8de1f07ea26e2f", "post-epoch-paint.ts")
  .replace("@semio-tech/framework/browser-bundle/patch-handoff", patch)
  .replace("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts", receipt));
const actor = read(stage, pin, "/🖼️surface-rendering/🟦️.ts");
const body = actor.slice(actor.indexOf("  private windowVisibleEvent("), actor.indexOf("  /** 🗂️ Re-projects"));
const fields = actor.split("\n").filter(line => /private postEpoch:|private readonly activeRefreshes =/.test(line));
expect(fields).toHaveLength(2);
const { build } = await import(compile(`
import {PostEpochPaintLedger} from ${JSON.stringify(ledger)};
const windowViewContext = (view, id) => view[id];
const projectBrowserActorWindowRosterV1 = view => view.roster;
const browserActorInstanceSurfacesV1 = (_, windows) => windows;
const browserActorVisibleSurfacesV1 = ({windows}) => windows.map(({id}) => ({context:"window",surface:id,bodyKey:"body"}));
const encodePackValue = value => value;
const browserActorColdStatus = () => ({kind:"idle"});
const wipeBrowserActorValue = () => {};
export function build(MOUNT_AUTHORITY_ENABLED) {
  return class {
    constructor(readonly session, readonly hub) {}
    ${fields.join("\n")}
    ${body}
  };
}
`));

const mount = { session: "actor", type: "mount", sequence: 1, windowId: "plan", kind: "plan", incarnation: "old" } as const;
const owner = {
  scope: {spaceId: "site", documentId: "bim"}, clientInstanceId: "client", verifiedSurfaceId: "surface",
  activationGeneration: "4", instanceId: 3, lifetime: {activationGeneration: 4n, instanceId: 3, guestLifetime: 7n},
  mount, paneEpoch: 1n,
};
const base = { scope: owner.scope, verifiedSurfaceId: "surface", activationGeneration: "4", instanceId: 3 };
const offer = { ...base, kind: "browser-actor-ui-patch", receipt: [4, 3, 7, 1], patches: [{ surface: "plan", baseRevision: 0, revision: 8, ops: [] }] };
const ack = { ...base, kind: "browser-actor-ui-patch-result", clientInstanceId: "client", receipt: offer.receipt, verdicts: [{ surface: "plan", revision: 8, outcome: "acknowledged" }] };
const fresh = { kind: "fresh", lifetime: owner.lifetime, mount, paneEpoch: owner.paneEpoch, surface: "plan", receipt: offer.receipt, revision: 8 };

function fixture(enabled = true) {
  const child = {}, view = { plan: { activeWindowKindId: "plan" }, roster: [{ id: "plan", windowKindId: "plan" }] };
  let current: typeof mount | null = mount;
  const inputs: unknown[] = [], challenges: unknown[] = [];
  const session = {
    child, lifetime: owner.lifetime, generation: 4n, renderedViewState: view,
    artifact: { browserActorViewState: view, openClientInstanceId: owner.clientInstanceId }, closed: false,
    abort: new AbortController(), windowKeys: new Set(["plan"]), scope: owner.scope,
    lease: { renderSurfaces: () => ({ windows: [] }), fields: () => ({ surface: { surfaceId: owner.verifiedSurfaceId } }) },
    mountPaintReceiver: () => ({ current: () => current }),
    offerFirstPaint(binding: object) { challenges.push(binding); return binding; },
  };
  const patches = {
    async driveTurnResult(_: unknown, _child: unknown, check: () => void, _pub: unknown, _reply: unknown, _ingress: unknown, observe: any) {
      check(); observe.offer({}, offer); observe.feedback(offer, ack); observe.settled(fresh); return 0;
    },
  };
  const Reader = build(enabled);
  const reader = new Reader(session, { lanes: { enqueueTurn: (work: () => Promise<unknown>) => work() }, patches });
  const render = async (window: unknown) => { inputs.push(window); return {}; };
  return { reader, render, inputs, challenges, patches, retire: () => { current = null; } };
}

test("challenge waits for the full refresh and a duplicate cannot discard pending custody", async () => {
  const f = fixture();
  const hold = Promise.withResolvers<void>(), entered = Promise.withResolvers<void>();
  const original = f.patches.driveTurnResult;
  f.patches.driveTurnResult = async (...args: Parameters<typeof original>) => {
    await original(...args);
    entered.resolve();
    await hold.promise;
    return 0;
  };
  const child = f.reader.session.child, token = {};
  const run = f.reader.refreshPostEpochPaint(child, token, owner, f.render, (terminal: unknown) => terminal);
  await entered.promise;
  expect(f.challenges).toEqual([]);
  expect(await f.reader.refreshPostEpochPaint(child, token, owner, f.render, () => fresh)).toBeNull();
  expect(f.inputs).toHaveLength(1);
  hold.resolve();
  const current = await run;
  expect(current).toMatchObject({ mount, revision: 8, receipt: offer.receipt, clientInstanceId: "client" });
  expect(f.challenges).toEqual([current]);
  const next = await f.reader.refreshPostEpochPaint(child, {}, owner, f.render, () => null);
  expect(next).toBeNull();
});

test("foreign, superseded or absent proof cannot launch a challenge", async () => {
  const f = fixture();
  const child = f.reader.session.child;
  const wrongs = [
    null, { ...fresh, paneEpoch: 3n }, { ...fresh, scope: owner.scope },
    { ...fresh, receipt: [4, 3, 7, 2] }, { ...fresh, revision: 7 }, { ...fresh, mount: { ...mount, incarnation: "foreign" } },
  ];
  for (const proof of wrongs) expect(await f.reader.refreshPostEpochPaint(child, {}, owner, f.render, () => proof)).toBeNull();
  expect(f.challenges).toEqual([]);
  const original = f.patches.driveTurnResult;
  f.patches.driveTurnResult = async (...args: Parameters<typeof original>) => {
    await original(...args);
    f.retire();
    return 0;
  };
  await expect(f.reader.refreshPostEpochPaint(child, {}, owner, f.render, () => fresh)).rejects.toThrow("stale pane refresh epoch");
  expect(f.challenges).toEqual([]);
});

test("staged gate denies the dedicated scheduler and Worker preserves browser client provenance", async () => {
  const f = fixture(false);
  expect(await f.reader.refreshPostEpochPaint(f.reader.session.child, {}, owner, f.render, () => fresh)).toBeNull();
  expect(f.inputs).toEqual([]);
  expect(f.challenges).toEqual([]);
  const p = read(stage, pin, "/🩹️ui-patch-reconciliation/🟦️.ts");
  expect(p).toContain("type WorkerUiPatchResult = BrowserActorUiPatchResultV1 & Readonly<{ clientInstanceId: string }>");
  expect(p).toContain("new Promise<WorkerUiPatchResult>");
  const s = read(stage, pin, "/🧷️actor-reservation/🗃️state/🟦️.ts");
  expect(s).toContain("readonly resolve: (result: WorkerUiPatchResult) => void");
});

test("the complete coordinator's final challenge agrees with neutral cases and independent SQLite", async () => {
  const db = new Database(":memory:");
  try {
    const valid = db.query("SELECT ?1='fresh' AND ?2=1 AND ?3=8 AND ?4='[4,3,7,1]' AS allowed");
    const f = fixture();
    for (const row of vectors) {
      const currentReceipt = [4, ...row.receipt.slice(1)];
      const currentRevision = row.revision + 1;
      const terminal = { ...fresh, kind: row.outcome, paneEpoch: BigInt(row.epoch), receipt: currentReceipt, revision: currentRevision };
      const result = await f.reader.refreshPostEpochPaint(f.reader.session.child, {}, owner, f.render, () => terminal);
      const reference = valid.get(row.outcome, Number(row.epoch), currentRevision, JSON.stringify(currentReceipt));
      expect(Boolean(result), row.name).toBe(row.accepted);
      expect(reference, row.name).toEqual({ allowed: Number(Boolean(result)) });
    }
  } finally { db.close(); }
});

test("the actual coordinator requires a dedicated wire terminal proof for the issued refresh ID", async () => {
  const stage = "bim-pane-render-wire-coordinator-stage", pin = "19e99cb51059b020042281cb3f4ede0ab1222f0448f0b869260682c36bde4a67";
  const decoder = compile(read(stage, pin, "/pane-render-proof.ts")
    .replace("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts", receipt));
  const source = read(stage, pin, "/🖼️surface-rendering/🟦️.ts");
  const begin = source.indexOf("  async refreshPostEpochPaint("), end = source.indexOf("  /** 🗂️ Re-projects", begin);
  expect(begin).toBeGreaterThan(-1);
  expect(end).toBeGreaterThan(begin);
  const part = source.slice(begin, end);
  expect(part).not.toContain("readFresh");
  const { Reader } = await import(compile(`
import {PostEpochPaintLedger} from ${JSON.stringify(ledger)};
import {readPaneRenderOutcome} from ${JSON.stringify(decoder)};
const MOUNT_AUTHORITY_ENABLED = true;
export class Reader {
  private postEpoch = null;
  private activeRefreshes = new WeakSet();
  constructor(readonly session, readonly refresh) {}
  refreshPaneAfterLifecycle(...args) { return this.refresh(...args); }
  ${part}
}
`));
  const child = {}, issued: object[] = [], posted: object[] = [], finishes: string[] = [];
  const session = {
    child, lifetime: owner.lifetime, generation: 4n, artifact: {openClientInstanceId: owner.clientInstanceId}, scope: owner.scope,
    lease: {fields: () => ({ surface: { surfaceId: owner.verifiedSurfaceId } })},
    mountPaintReceiver: () => ({ current: () => mount }),
    mountTransitionAcknowledged: (candidate: object) => candidate === mount || JSON.stringify(candidate) === JSON.stringify(mount),
    offerFirstPaint(binding: object) { finishes.push("challenge"); return binding; },
    cancelFirstPaintReoffers() {},
    startFirstPaintReoffers(_: object, _token: object, _mount: object, challenge: object) { posted.push(challenge); return true; },
  };
  const rendered = { tag: "surface-visible", val: { surface: { instance: 3, surface: "plan" } } };
  const reader = new Reader(session, async (_child: object, _window: string, _kind: string, check: () => void, render: any, observer: any, done: () => object) => {
    check();
    const terminal = await render(rendered, check);
    observer.offer(terminal, offer);
    observer.feedback(offer, ack);
    observer.settled(terminal);
    finishes.push("guest terminal");
    return done();
  });
  const guest = (tag: string, delta = 0n) => async (request: object, event: object, check: () => void) => {
    check(); issued.push(request);
    expect(event).toEqual(rendered);
    return { status: { tag: "idle" }, paneRenderOutcome: { tag, val: { request: { ...request, refreshId: 9n + delta },
      surface: { instance: 3, surface: "plan" }, revision: 8n, patchReceipt: { lifetime: owner.lifetime, patchSequence: 1n } } } };
  };
  expect(await reader.refreshPostEpochPaint(child, {}, owner, 9n, guest("unchanged"))).toBeNull();
  expect(await reader.refreshPostEpochPaint(child, {}, owner, 9n, guest("refreshed", 1n))).toBeNull();
  expect(posted).toEqual([]);
  const result = await reader.refreshPostEpochPaint(child, {}, owner, 9n, guest("refreshed"));
  expect(issued.at(-1)).toEqual({ lifetime: owner.lifetime, paneEpoch: 1n, transitionSequence: 1n, refreshId: 9n, windowId: "plan", windowKindId: "plan" });
  expect(result).toMatchObject({ mount, receipt: offer.receipt, revision: 8 });
  expect(posted).toEqual([result]);
  expect(finishes.slice(-2)).toEqual(["guest terminal", "challenge"]);
});
