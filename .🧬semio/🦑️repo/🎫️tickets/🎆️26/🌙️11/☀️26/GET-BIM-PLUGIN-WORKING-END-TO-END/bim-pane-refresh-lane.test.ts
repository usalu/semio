import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { BrowserPaintReceipts } from "./bim-browser-paint-receipts";

const files = new URL("./🗑️generated/", import.meta.url);
function staged(stage: string, pin: string, suffix: string) {
  const dir = new URL(stage + "/", files), read = (name: string) => readFileSync(new URL(name, dir));
  const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
  const receipt = read("review.json");
  expect(sha(receipt)).toBe(pin);
  const review = JSON.parse(receipt.toString()) as { changes: { path: string; after: string }[] };
  const entry = review.changes.find(row => row.path.endsWith(suffix))!;
  const bytes = read(entry.after);
  expect(sha(bytes)).toBe(entry.after);
  return bytes.toString();
}
const lane = "bim-pane-refresh-lane-stage", lanePin = "236c8edefcbd9a98a85d5840548b477f3fd7c1c7dec9e42a1bf91c4a81d3210b";
const dispatch = "bim-first-paint-custody-stage", dispatchPin = "de83c2d609c918ac505fc15125dee030d815840ea72298c4c5946369be99b2a1";
const compile = (source: string) => import("data:text/javascript;base64," +
  Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64"));

test("a first-paint acknowledgement reaches TypeScript even when the Rust worker exists", async () => {
  const entry = staged(dispatch, dispatchPin, "/🏪️store/👷️worker/🟦️.ts");
  const start = entry.indexOf("function dispatchBackboneWorkerRequest"), end = entry.indexOf("\n}\n", start);
  expect(start).toBeGreaterThan(-1);
  expect(end).toBeGreaterThan(start);
  const { dispatchBackboneWorkerRequest } = await compile('const encodeBackboneWorkerRequest = value => value;\nexport ' + entry.slice(start, end + 2));
  const sent: { kind: string }[] = [], rust: unknown[] = [];
  dispatchBackboneWorkerRequest({ kind: "browser-actor-mount-paint-challenge-ack" }, { handleRequestBytes: (value: unknown) => rust.push(value) }, (value: { kind: string }) => sent.push(value));
  expect(sent.map(value => value.kind)).toEqual(["browser-actor-mount-paint-challenge-ack"]);
  expect(rust).toEqual([]);
  expect(entry).not.toContain("reservation.offerFirstPaint(request.transition)");
  const state = staged(dispatch, dispatchPin, "/🧷️actor-reservation/🗃️state/🟦️.ts");
  expect(state).toContain("this.mountPaintChallenges.issue(binding)");
  expect(state).not.toContain("this.mountPaintChallenges.issue({ ...patch, mount })");
});

test("reoffering the exact challenge reuses its committed witness and a closed pane cannot replay", async () => {
  const source = staged(dispatch, dispatchPin, "/🪟️browser-actor-messages/first-presentation-challenge.ts");
  const bankModule = pathToFileURL(import.meta.dir + "/bim-browser-paint-receipts.ts").href;
  const { BrowserFirstPaint } = await compile(source.replace("./paint-receipts.ts", bankModule));
  const bank = new BrowserPaintReceipts(), browser = new BrowserFirstPaint(bank);
  const mount = { session: "actor", type: "mount", sequence: 1, windowId: "plan", kind: "plan", incarnation: "old" } as const;
  const owner = { scope: {spaceId: "site", documentId: "bim"}, clientInstanceId: "client", verifiedSurfaceId: "surface", activationGeneration: "4", instanceId: 0 };
  const patch = { ...owner, surface: "plan", revision: 7, receipt: [1, 0, 1, 1] };
  const offer = { ...patch, kind: "browser-actor-mount-paint-challenge", challenge: "1", mount };
  const ack: unknown[] = [];
  let owns = true;
  bank.appliedPatch(patch);
  expect(browser.offer(offer)).toBe(true);
  expect(browser.offer({ ...offer })).toBe(true);
  expect(ack).toHaveLength(0);
  const commit = browser.capture(owner, mount, 7, () => owns, (value: unknown) => { ack.push(value); return true; });
  expect(commit()).toBe(true);
  expect(commit()).toBe(false);
  expect(browser.offer({ ...offer })).toBe(true);
  expect(ack).toHaveLength(2);
  expect(ack[0]).toEqual(ack[1]);
  owns = false;
  expect(browser.offer({ ...offer })).toBe(true);
  expect(ack).toHaveLength(2);
  expect(browser.confirm({ ...offer, kind: "browser-actor-mount-paint-challenge-confirmed" })).toBe(false);
  expect(bank.get(owner, mount, 7)).toBeNull();
});

test("the dedicated refresh is serialized and refuses a replaced view after scheduler return", async () => {
  const source = staged(lane, lanePin, "/🖼️surface-rendering/🟦️.ts");
  const start = source.indexOf("  private windowVisibleEvent("), end = source.indexOf("  /** 🗂️ Re-projects", start);
  expect(start).toBeGreaterThan(-1);
  expect(end).toBeGreaterThan(start);
  const imports = [
    "const windowViewContext = (view, id) => view[id];",
    "const projectBrowserActorWindowRosterV1 = view => view.roster;",
    "const browserActorInstanceSurfacesV1 = (_, windows) => windows;",
    'const browserActorVisibleSurfacesV1 = ({windows}) => windows.map(({id}) => ({context:"window",surface:id,bodyKey:"body"}));',
    "const encodePackValue = value => value;",
    'const browserActorColdStatus = () => ({kind:"idle"});',
    "const wipeBrowserActorValue = value => { value.wiped = true; };",
  ].join("\n");
  const { Reader } = await compile(imports + "\nexport class Reader { constructor(readonly session,readonly hub) {}\n" + source.slice(start, end) + "\n}");
  const child = {}, view = {
    plan: { activeWindowKindId: "plan" }, section: { activeWindowKindId: "section" },
    roster: [{ id: "plan", windowKindId: "plan" }, { id: "section", windowKindId: "section" }],
  };
  const session = {
    child, lifetime: { instanceId: 3 }, renderedViewState: view, artifact: { browserActorViewState: view }, closed: false,
    abort: new AbortController(), windowKeys: new Set(["plan", "section"]), lease: { renderSurfaces: () => ({ windows: [] }) },
  };
  const ready = Promise.withResolvers<void>(), afterRenderStarted = Promise.withResolvers<void>(), terminal = Promise.withResolvers<{ receipt: number }>();
  const transcript: unknown[] = [];
  const observer = { offer() {}, feedback() {}, settled() {} };
  const reader = new Reader(session, {
    lanes: { enqueueTurn: async (run: () => Promise<void>) => { await ready.promise; return run(); } },
    patches: { driveTurnResult: (value: unknown, owner: object, check: () => void, pub: null, reply: undefined, ingress: undefined, observe: object) => {
      check();
      transcript.push({ value, owner, pub, reply, ingress, observe });
      return 0;
    } },
  });
  const result = await (async () => {
    const running = reader.refreshPaneAfterLifecycle(child, "section", "section", () => {}, (event: unknown) => {
      transcript.push(event);
      afterRenderStarted.resolve();
      return terminal.promise;
    }, observer);
    expect(transcript).toEqual([]);
    ready.resolve();
    await afterRenderStarted.promise;
    expect(transcript).toEqual([{ tag: "surface-visible", val: { surface: { instance: 3, surface: "section" }, bodyKey: "body", viewState: view.section } }]);
    const result = { receipt: 1 };
    terminal.resolve(result);
    await running;
    return result;
  })();
  expect(transcript.at(-1)).toEqual({ value: result, owner: child, pub: null, reply: undefined, ingress: undefined, observe: observer });
  const stale = { receipt: 2, wiped: false };
  await expect(reader.refreshPaneAfterLifecycle(child, "plan", "plan", () => {}, async () => {
    session.artifact.browserActorViewState = { ...view };
    return stale;
  }, observer)).rejects.toThrow("stale pane refresh");
  expect(stale.wiped).toBe(true);
  expect(transcript).toHaveLength(2);
});
