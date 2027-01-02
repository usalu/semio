import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import { browserPaintReceiptsFor,captureAppliedBrowserPaint } from "./bim-captured-browser-paint";
import type { PaintOwner, PaintReceipt } from "./bim-browser-paint-receipts";

type Row = {path:string;before:string|null;after:string};
const stage = new URL("./🗑️generated/bim-browser-stable-presented-paint-stage/",import.meta.url);
const receipt = readFileSync(new URL("review.json",stage));
const review = JSON.parse(receipt.toString()) as {changes:Row[];parentPin:string;wirePin:string};
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes,"hex");
const source = (suffix: string) => {
  const row = review.changes.find(row => row.path.endsWith(suffix))!;
  const bytes = readFileSync(new URL(row.after,stage));
  expect(sha(bytes)).toBe(row.after);
  return bytes.toString("utf8");
};
const importTs = async (input: string) => import("data:text/javascript;base64," +
  Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(input)).toString("base64"));
const owner: PaintOwner = {
  scope:{spaceId:"site",documentId:"bim"},clientInstanceId:"client",
  verifiedSurfaceId:"surface",activationGeneration:"4",instanceId:0,
};
const mount = {session:"actor",type:"mount",sequence:1,windowId:"plan",kind:"plan",incarnation:"first"} as const;
const paint: PaintReceipt = { ...owner, kind:"browser-actor-mount-paint",mount,surface:"plan",revision:1,receipt:[1,3] };

test("the staged presentation threads exact paint through primary, extra and spawned panes", () => {
  expect(sha(receipt)).toBe("b19f78210a94be2e46f2318b5351a2a2dcc8b8d1083eba8ba12bfae4afd626a8");
  expect(sha(readFileSync(new URL("../schedule-outline-disabled-mount-custody/review.json",stage)))).toBe(review.parentPin);
  expect(sha(readFileSync(new URL("../bim-worker-paint-receipt-stage/review.json",stage)))).toBe(review.wirePin);
  const renderer = source("🟠️mode-windows/🟦️.tsx");
  expect(renderer.match(/originalPaint=\{paint\?\.originalPaint\}/gu)).toHaveLength(3);
  expect(renderer).toContain("readPresentedPaint(windowId, guestId, browserActorStore)");
  expect(renderer).toContain("readPresentedPaint(kind.id, kind.id, browserActorStore)");
  expect(renderer).toContain("readPresentedPaint(instance.id, instance.id, browserActorStore)");
  const browser = source("🧵️backbone-worker/🟦️.ts");
  expect(browser).toContain('message.kind === "browser-actor-mount-paint"');
  expect(browser).toContain('!("wire" in messageEvent.data) || backboneWorkerRef.current !== worker');
  expect(source("captured-paint.ts")).toContain("const BROWSER_CONFIRMED_PAINT_ENABLED = false;");
});

test("the exact staged patch handler registers paint before posting and the action closure never upgrades stale input", async () => {
  const patch = source("🪟️browser-actor-messages/🟦️.ts").split("export function handleBrowserActorUiPatchMessage")[1]!.split("/** 🏔️")[0]!;
  const implementation = await importTs(`export default function make({documentRuntimeKeyV1,canonicalSurfaceId,applyBrowserActorUiPatchesV1,
    browserActorWindowPatchKeysV1,browserActorPanelKeysV1,encodeBackboneWorkerRequest,browserPaintReceiptsFor}) {
    const BROWSER_CONFIRMED_PAINT_ENABLED = true;
    return function handleBrowserActorUiPatchMessage${patch}
  }`);
  const actions = {};
  const bank = browserPaintReceiptsFor(actions);
  let revision = 1;
  const store = {getRevisionSnapshot: () => revision};
  const windows = new Map([["plan",store]]);
  const entry = {scope:owner.scope,clientInstanceId:owner.clientInstanceId,session:{app:{dialect:"bim"},instanceId:19}};
  const retained = {...owner,actions,sessionInstanceId:19,windows};
  const handler = implementation.default({
    documentRuntimeKeyV1: () => "document",canonicalSurfaceId: () => owner.verifiedSurfaceId,
    applyBrowserActorUiPatchesV1: () => ({ stores:{windows},sectionsChanged:false,verdicts:[{surface:"plan",revision,outcome:"acknowledged"}] }),
    browserActorWindowPatchKeysV1: () => new Map(),browserActorPanelKeysV1: () => [],
    encodeBackboneWorkerRequest: (message: unknown) => message,browserPaintReceiptsFor,
  });
  let readyWhenPosted = false;
  const { receipt: wireReceipt } = paint;
  handler({
    openDocumentSessionsRef:{current:new Map([["document",entry]])},browserActorUiByRuntimeKeyRef:{current:new Map([["document",retained]])},
    setBrowserActorUiVersion: () => {},publishUiRefreshSectionsV1: () => {},uiRefreshCacheRef:{current:null},
    message:{...owner,kind:"browser-actor-ui-patch",receipt:wireReceipt,patches:[]},
    worker:{postMessage: () => { readyWhenPosted = bank.confirm(paint); }},isWorkerCurrent: () => true,
    core:{shellStateRef:{current:{pluginRuntime:{session:null},layout:{extraWindowInstances:[]}}}},
  });
  expect(readyWhenPosted).toBe(true);

  const ledger = source("🎯️input-ledger/🟦️.ts").split("export function capturePaintedWindowDispatchV1")[1]!.split("/** 🔏️")[0]!;
  const exact = await importTs(`const inputActionWithWindowV1 = (action,windowId) => ({...action,windowId});
    export function capturePaintedWindowDispatchV1${ledger}`);
  const fromPaint = captureAppliedBrowserPaint(bank,owner,mount,store,() => true)!;
  const sent: unknown[] = [];
  const submit = exact.capturePaintedWindowDispatchV1((action: unknown) => sent.push(action),"plan",fromPaint.originalPaint,fromPaint.isCurrent);
  const userAction = {action:"bimOutlinePage",originalPaint:{mount:{...mount,incarnation:"foreign"},revision:2}};
  submit(userAction);
  revision = 2;
  submit(userAction);
  expect(sent).toEqual([
    {action:"bimOutlinePage",windowId:"plan",originalPaint:{mount,revision:1}},
    {action:"bimOutlinePage",windowId:"plan"},
  ]);
});
