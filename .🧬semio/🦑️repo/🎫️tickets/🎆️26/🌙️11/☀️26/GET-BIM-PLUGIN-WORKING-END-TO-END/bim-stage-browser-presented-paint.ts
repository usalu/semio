import assert from "node:assert/strict";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import { join } from "node:path";

const ticket = import.meta.dirname;
const generated = join(ticket,"🗑️generated");
const parent = join(generated,"schedule-outline-disabled-mount-custody");
const wire = join(generated,"bim-worker-paint-receipt-stage");
const out = join(generated,"bim-browser-stable-presented-paint-stage");
const elements = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
const shell = elements + "🏛️ShellHost/";
const messages = shell + "🧵️backbone-worker/🪟️browser-actor-messages/";
const parentPin = "6028fe97a13688cbf5edb1a961d01d1d4f5129d09a0577272aa79890f98f47c9";
const wirePin = "489bc636bc7a0935a087c033cf1b58aee5dcd80603c0912d700bf156a3644204";
const nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const sha = (bytes:string | Uint8Array) => Bun.SHA256.hash(bytes,"hex");
const receipt = await readFile(join(parent,"review.json"));
const rooted = await readFile(join(generated,"bim-candidate-source-1625.json"));
assert.equal(sha(receipt),parentPin);
assert.equal(sha(rooted),nativePin);
assert.equal(sha(await readFile(join(wire,"review.json"))),wirePin);
const { root } = JSON.parse(rooted.toString());
const objects = new Map<string,string>(JSON.parse(receipt.toString()).changes.map((row:{path:string;after:string}) => [row.path,row.after]));
await mkdir(out,{recursive:true});
const changes: {path:string;before:string|null;after:string;source:"object";stage:"host"}[] = [];

/** 🧰️ Selects one browser preimage from its sealed parent. */
async function load(path: string, pin: string) {
  const hash = objects.get(path);
  const bytes = await readFile(hash ? join(parent,hash) : join(root,path));
  assert.equal(sha(bytes),pin,path);
  return bytes.toString();
}

/** 🧷️ Verifies the insertion anchor before staging an edit. */
function change(source:string,anchor:string,replacement:string) {
  assert.equal(source.split(anchor).length,2,anchor);
  return source.replace(anchor,replacement);
}

/** 📦️ Stages a parsed immutable browser source object. */
async function save(path:string,before:string|null,source:string) {
  if (before === null) await assert.rejects(readFile(join(root,path)),{code:"ENOENT"});
  new Bun.Transpiler({loader:path.endsWith(".tsx")?"tsx":"ts"}).transformSync(source);
  const after = sha(source);
  await writeFile(join(out,after),source);
  changes.push({path,before,after,source:"object",stage:"host"});
}

await save(messages+"paint-receipts.ts",null,await readFile(join(ticket,"bim-browser-paint-receipts.ts"),"utf8"));
const capture = change(await readFile(join(ticket,"bim-captured-browser-paint.ts"),"utf8"),
  '"./bim-browser-paint-receipts"','"./paint-receipts.ts"');
await save(messages+"captured-paint.ts",null,`export const BROWSER_CONFIRMED_PAINT_ENABLED = false;\n${capture}`);

const patchPath = messages+"🟦️.ts";
const patchPin = "ceb860a0d95fa9392f096dc1be893c5ba9882c4e9aef5f2ebb40504c4a7f22e7";
let patch = await load(patchPath,patchPin);
patch = 'import { BROWSER_CONFIRMED_PAINT_ENABLED, browserPaintReceiptsFor } from "./captured-paint.ts";\n' + patch;
patch = change(patch,'  answer(applied.verdicts);',`  if (BROWSER_CONFIRMED_PAINT_ENABLED && live !== undefined && isWorkerCurrent()) {
    const bank = browserPaintReceiptsFor(live.actions);
    for (const verdict of applied.verdicts) {
      if (verdict.outcome !== "acknowledged" || live.windows.get(verdict.surface)?.getRevisionSnapshot() !== verdict.revision) continue;
      bank.appliedPatch({ scope: message.scope, clientInstanceId: message.clientInstanceId, verifiedSurfaceId: message.verifiedSurfaceId,
        activationGeneration: message.activationGeneration, instanceId: message.instanceId,
        receipt: message.receipt, surface: verdict.surface, revision: verdict.revision });
    }
  }
  answer(applied.verdicts);`);
await save(patchPath,patchPin,patch);

const backbonePath = shell+"🧵️backbone-worker/🟦️.ts";
const backbonePin = "66863d16fbfcd50078ed01b186e5d0291e516e0b27e46912fa7a13b4d2bb7a23";
let backbone = await load(backbonePath,backbonePin);
backbone = 'import { BROWSER_CONFIRMED_PAINT_ENABLED, browserPaintReceiptsFor } from "./🪟️browser-actor-messages/captured-paint.ts";\n' + backbone;
backbone = change(backbone,'      if (message.kind === "closeReceipt") return;',`      if (message.kind === "browser-actor-mount-paint") {
        if (!BROWSER_CONFIRMED_PAINT_ENABLED || !("wire" in messageEvent.data) || backboneWorkerRef.current !== worker || message.instanceId !== 0) return;
        const runtimeKey = documentRuntimeKeyV1({ kind: "hub", dataClass: "persistedShared", ...message.scope });
        const entry = openDocumentSessionsRef.current.get(runtimeKey);
        const retained = browserActorUiByRuntimeKeyRef.current.get(runtimeKey);
        if (!entry || !retained || entry.clientInstanceId !== message.clientInstanceId || retained.clientInstanceId !== message.clientInstanceId ||
            retained.sessionInstanceId !== entry.session.instanceId || retained.verifiedSurfaceId !== message.verifiedSurfaceId ||
            retained.activationGeneration !== message.activationGeneration || retained.windows.get(message.surface)?.getRevisionSnapshot() !== message.revision) return;
        if (browserPaintReceiptsFor(retained.actions).confirm(message)) setBrowserActorUiVersion(version => version + 1);
        return;
      }
      if (message.kind === "closeReceipt") return;`);
await save(backbonePath,backbonePin,backbone);

const mountPath = shell+"⌨️window-scope/mount.ts";
const mountPin = "194fee45b31483a87464ea2c42139568eaf524cbc11b33897031735662fa4280";
let mount = await load(mountPath,mountPin);
mount = change(mount,"    snapshot(): readonly WindowMountEventV1[]",`    current(windowId: string): WindowMountEventV1 | null { return mounted.get(windowId)?.event ?? null; },
    snapshot(): readonly WindowMountEventV1[]`);
await save(mountPath,mountPin,mount);

const ledgerPath = shell+"🎯️input-ledger/🟦️.ts";
const ledgerPin = "86934dc2547b7bb117a7265a9020e6a7cde7aeebe50122673ed8489f287a0c57";
let ledger = await load(ledgerPath,ledgerPin);
ledger = change(ledger,"source: BrowserActorOriginalPaintV1 | undefined): (action:",
  "source: BrowserActorOriginalPaintV1 | undefined, paintIsCurrent?: () => boolean): (action:");
ledger = change(ledger,"return dispatch(paint === undefined ? owned : { ...owned, originalPaint: paint }, ...rest);",
  "return dispatch(paint === undefined || paintIsCurrent?.() === false ? owned : { ...owned, originalPaint: paint }, ...rest);");
await save(ledgerPath,ledgerPin,ledger);

const interpreterPath = elements+"🗣️Interpreter/🟦️.tsx";
const interpreterPin = "bd64175b9344fb9c9ce84837edf090058d59f90231e8ca959ce4a725dc9ee801";
let interpreter = await load(interpreterPath,interpreterPin);
interpreter = change(interpreter,"localDocumentOwner = null, originalPaint, onAction,","localDocumentOwner = null, originalPaint, paintIsCurrent, onAction,");
interpreter = change(interpreter,'BrowserActorOriginalPaintV1 } & Pick<UiInterpreterContext',
  'BrowserActorOriginalPaintV1; readonly paintIsCurrent?: () => boolean } & Pick<UiInterpreterContext');
interpreter = change(interpreter,"capturePaintedWindowDispatchV1(onAction, windowId, originalPaint), [onAction, windowId, originalPaint]",
  "capturePaintedWindowDispatchV1(onAction, windowId, originalPaint, paintIsCurrent), [onAction, windowId, originalPaint, paintIsCurrent]");
await save(interpreterPath,interpreterPin,interpreter);

const hostPath = shell+"📋️panel-hosting/🟦️.tsx";
const hostPin = "142a8995d3520f4230d00acb13b888ffccd19f47bd83b163c1e626162a6925fb";
let host = await load(hostPath,hostPin);
host = 'import { BROWSER_CONFIRMED_PAINT_ENABLED, browserPaintReceiptsFor, captureAppliedBrowserPaint } from "../🧵️backbone-worker/🪟️browser-actor-messages/captured-paint.ts";\n' + host;
host = 'import type { ReadPresentedWindowPaint } from "./🟠️mode-windows/🟦️.tsx";\n' + host;
host = change(host,"  const windowMenu = ",`  const actorUiRef = core.browserActorUiByRuntimeKeyRef;
  const readPresentedPaint: ReadPresentedWindowPaint = useCallback((windowId, guestWindowId, store) => {
    if (!BROWSER_CONFIRMED_PAINT_ENABLED || actor === null || currentDocumentRuntimeKey === null || !store) return;
    const local = windowMountEvents.current(windowId);
    if (!local) return;
    const retained = actorUiRef.current.get(currentDocumentRuntimeKey);
    const acknowledged = acknowledgedMountTransition(windowId, local.incarnation);
    if (!retained || retained.actions !== actor || retained.windows.get(guestWindowId) !== store || acknowledged?.windowId !== guestWindowId) return;
    const ownsPresentation = () => {
      const current = actorUiRef.current.get(currentDocumentRuntimeKey);
      return current?.actions === actor && current.windows.get(guestWindowId) === store &&
        acknowledgedMountTransition(windowId, local.incarnation) === acknowledged;
    };
    return captureAppliedBrowserPaint(browserPaintReceiptsFor(actor), {
      scope: retained.scope,clientInstanceId: retained.clientInstanceId,verifiedSurfaceId: retained.verifiedSurfaceId,
      activationGeneration: retained.activationGeneration,instanceId: 0,
    }, acknowledged, store, ownsPresentation);
  }, [actorUiRef,actor,currentDocumentRuntimeKey,windowMountEvents,acknowledgedMountTransition]);
  const windowMenu = `);
host = change(host," = useModeWindows({ focusedModeId:", " = useModeWindows({ readPresentedPaint, mountTransitionVersion, focusedModeId:");
await save(hostPath,hostPin,host);

const modePath = shell+"📋️panel-hosting/🟠️mode-windows/🟦️.tsx";
const modePin = "26af69f85d6785c9ddb08c9fbd25878fbbacc69881d71a3b4f3ad43bebc95d33";
let mode = await load(modePath,modePin);
mode = 'import type { PresentedPaint } from "../../🧵️backbone-worker/🪟️browser-actor-messages/captured-paint.ts";\n' + mode;
mode = change(mode,"export function useModeWindows({ scope,",`export type ReadPresentedWindowPaint = (windowId: string, guestWindowId: string,
  store: Readonly<{ getRevisionSnapshot(): number }> | undefined) => PresentedPaint | undefined;

export function useModeWindows({ readPresentedPaint, mountTransitionVersion, scope,`);
mode = change(mode,'readonly spawnedWorkspaceGeneration: number | null }', 
  'readonly spawnedWorkspaceGeneration: number | null; readonly readPresentedPaint: ReadPresentedWindowPaint; readonly mountTransitionVersion: number }');
mode = change(mode,"        const actorState = browserActorStore?.getState();",
  "        const paint = readPresentedPaint(windowId, guestId, browserActorStore);\n        const actorState = browserActorStore?.getState();");
mode = change(mode,"<InterpretedUiNode windowId={windowId} guestWindowId={guestId}",
  "<InterpretedUiNode windowId={windowId} guestWindowId={guestId} originalPaint={paint?.originalPaint} paintIsCurrent={paint?.isCurrent}");
mode = change(mode,"browserActorUi, browserActorUiVersion, primaryMediaHandle,",
  "browserActorUi, browserActorUiVersion, readPresentedPaint, mountTransitionVersion, primaryMediaHandle,");
mode = change(mode,"      const bodyStore = browserActorStore ?? windowUiByWindowId[kind.id]", 
  "      const paint = readPresentedPaint(kind.id, kind.id, browserActorStore);\n      const bodyStore = browserActorStore ?? windowUiByWindowId[kind.id]");
mode = change(mode,"<InterpretedUiNode windowId={kind.id} windowUtilityId=",
  "<InterpretedUiNode windowId={kind.id} originalPaint={paint?.originalPaint} paintIsCurrent={paint?.isCurrent} windowUtilityId=");
mode = change(mode,"<InterpretedUiNode windowId={instance.id} windowUtilityId=",
  "<InterpretedUiNode windowId={instance.id} originalPaint={paint?.originalPaint} paintIsCurrent={paint?.isCurrent} windowUtilityId=");
const extraAnchor = mode.split("\n").find(line => line.includes("const browserActorStore = ") && line.includes("instance.id"));
assert.ok(extraAnchor);
mode = change(mode,extraAnchor,extraAnchor+"\n      const paint = readPresentedPaint(instance.id, instance.id, browserActorStore);");
mode = change(mode,"    browserActorUiVersion,\n    builtNodeStoreFor,",
  "    browserActorUiVersion,\n    readPresentedPaint,\n    mountTransitionVersion,\n    builtNodeStoreFor,");
await save(modePath,modePin,mode);

const review = JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes,parentPin,wirePin,nativePin},null,2) + "\n";
await writeFile(join(out,"review.json"),review);
console.log(JSON.stringify({reviewSha256:sha(review),paths:changes.length}));
