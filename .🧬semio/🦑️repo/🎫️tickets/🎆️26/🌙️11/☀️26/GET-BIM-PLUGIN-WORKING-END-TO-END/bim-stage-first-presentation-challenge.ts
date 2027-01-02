import assert from "node:assert/strict";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import { join } from "node:path";

const ticket = import.meta.dirname;
const generated = join(ticket,"🗑️generated");
const parent = join(generated,"schedule-outline-disabled-stable-presented-paint");
const parentPin = "127468bf6336eb2c16242a7cf6c46276cb1c67c39fd450c2730d503fd64e0d1f";
const wirePin = "1eab48944ca14e3bbf506a0be22051313c9d160deae77665b69b8f5ed9f22d0c";
const out = join(generated,"bim-first-presentation-integration-stage");
const worker = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/";
const actor = worker + "🧷️actor-reservation/";
const browser = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
const shell = browser + "🏛️ShellHost/";
const messages = shell + "🧵️backbone-worker/🪟️browser-actor-messages/";
const sha = (bytes:string | Uint8Array) => Bun.SHA256.hash(bytes,"hex");
const base = await readFile(join(parent,"review.json"));
const wire = await readFile(join(generated,"bim-first-paint-challenge-stage/review.json"));
assert.equal(sha(base),parentPin);
assert.equal(sha(wire),wirePin);
const paths = new Map<string,string>(JSON.parse(base.toString()).changes.map((row:{path:string;after:string}) => [row.path,row.after]));
await mkdir(out,{recursive:true});
const changes: {path:string;before:string|null;after:string;source:"object";stage:"host"}[] = [];

/** 🧰️ Checks the source anchor before applying the stage edit. */
function change(source:string,anchor:string,replacement:string) {
  assert.equal(source.split(anchor).length,2,anchor);
  return source.replace(anchor,replacement);
}

/** 🗃️ Stages a parsed immutable source object. */
async function save(path:string,before:string|null,source:string) {
  new Bun.Transpiler({loader:path.endsWith(".tsx")?"tsx":"ts"}).transformSync(source);
  const after = sha(source);
  await writeFile(join(out,after),source);
  changes.push({path,before,after,source:"object",stage:"host"});
}

/** 🔖️ Rewrites a source object from its exact retained parent. */
async function edit(path:string,patch:(source:string)=>string) {
  const before = paths.get(path);
  assert.ok(before,path);
  const bytes = await readFile(join(parent,before));
  assert.equal(sha(bytes),before,path);
  await save(path,before,patch(bytes.toString()));
}

await save(worker+"mount-authority-policy.ts",null,'export const MOUNT_AUTHORITY_ENABLED = false;\n');
await edit(actor+"🗃️state/🟦️.ts",source => {
  source = 'import { MOUNT_AUTHORITY_ENABLED } from "../../mount-authority-policy.ts";\n'+source;
  source = change(source,'import { type MountReceiver, MountAdmissionError, mountAdmission, type MountMessageV1 }',
    'import { type MountReceiver, MountAdmissionError, MountPaintChallenges, mountAdmission, type MountMessageV1, type MountPaintChallengeV1, type MountPaintChallengeAckV1, type MountTransition }');
  source = change(source,'/** 🗃️ The single private session',`type InitialPaint = Omit<MountPaintChallengeV1, "kind" | "challenge">;
type AcknowledgedPatch = Omit<InitialPaint, "mount">;

/** 🗃️ The single private session`);
  source = change(source,'  private mountOwnerChild: DocumentBrowserActorChild | null = null;',`  private mountOwnerChild: DocumentBrowserActorChild | null = null;
  private mountPaintChallenges: MountPaintChallenges | null = null;
  private readonly acknowledgedMountPatches = new Map<string, AcknowledgedPatch>();`);
  source = change(source,'      this.mountActions?.close();','      this.mountActions?.close();\n      this.mountPaintChallenges = null;\n      this.acknowledgedMountPatches.clear();');
  source = change(source,'    await this.mountActions.receiver.receive(request.transition);',`    const receiver = this.mountActions.receiver;
    const closing = request.transition.type === "close" ? receiver.current(request.transition.windowId) : null;
    const delivery = receiver.receive(request.transition);
    if (closing && receiver.current(closing.windowId) === null) this.mountPaintChallenges?.retire(closing);
    await delivery;`);
  source = change(source,'  mountPaintReceiver(): MountReceiver | null {',`  recordMountPatch(offer: BrowserActorUiPatchOfferV1, clientInstanceId: string, surface: string, revision: number): void {
    if (!MOUNT_AUTHORITY_ENABLED || this.closed || this.abort.signal.aborted ||
        clientInstanceId !== this.artifact.openClientInstanceId ||
        !this.acknowledgedMountPatches.has(surface) && this.acknowledgedMountPatches.size >= 4096) return;
    this.acknowledgedMountPatches.set(surface, { scope: { ...offer.scope }, verifiedSurfaceId: offer.verifiedSurfaceId,
      activationGeneration: offer.activationGeneration, instanceId: offer.instanceId, clientInstanceId,
      surface, revision, receipt: [...offer.receipt] });
  }

  private currentMountPatch(binding: InitialPaint): boolean {
    const patch = this.acknowledgedMountPatches.get(binding.surface);
    return !!this.mountPaintReceiver() && !!patch && binding.instanceId === patch.instanceId &&
      binding.activationGeneration === this.generation.toString() && patch.activationGeneration === binding.activationGeneration &&
      binding.clientInstanceId === this.artifact.openClientInstanceId && patch.clientInstanceId === binding.clientInstanceId &&
      binding.verifiedSurfaceId === patch.verifiedSurfaceId && binding.scope.spaceId === patch.scope.spaceId &&
      binding.scope.documentId === patch.scope.documentId && binding.revision === patch.revision &&
      binding.revision === this.renderedSurfaceRevisions.get(binding.surface) && binding.receipt.length === patch.receipt.length &&
      binding.receipt.every((byte, index) => byte === patch.receipt[index]);
  }

  offerFirstPaint(mount: MountTransition): MountPaintChallengeV1 | null {
    const receiver = this.mountPaintReceiver();
    const patch = this.acknowledgedMountPatches.get(mount.windowId);
    if (!MOUNT_AUTHORITY_ENABLED || !receiver || !patch || receiver.admits(mount, patch.revision)) return null;
    this.mountPaintChallenges ??= new MountPaintChallenges(receiver, binding => this.currentMountPatch(binding));
    return this.mountPaintChallenges.issue({ ...patch, mount });
  }

  acknowledgeFirstPaint(ack: MountPaintChallengeAckV1) {
    return MOUNT_AUTHORITY_ENABLED ? this.mountPaintChallenges?.acknowledge(ack) ?? null : null;
  }

  mountPaintReceiver(): MountReceiver | null {`);
  return source;
});

await edit(actor+"🩹️ui-patch-reconciliation/🟦️.ts",source => change(source,
  '            this.session.renderedSurfaceRevisions.set(verdict.surface, verdict.revision);',
  '            this.session.renderedSurfaceRevisions.set(verdict.surface, verdict.revision);\n            this.session.recordMountPatch(offer, result.clientInstanceId, verdict.surface, verdict.revision);'));
await edit(actor+"🎯️action-dispatch/🟦️.ts",source => {
  source = change(source,"const painted = command?.secondaryKind !== undefined","const painted = tracked ? this.session.mountActionCurrent(request) : command?.secondaryKind !== undefined");
  return change(source," || tracked && !this.session.mountActionCurrent(request)","");
});
await edit(actor+"🟦️.ts",source => {
  source = change(source,"import type { MountMessageV1 }","import type { MountMessageV1, MountPaintChallengeAckV1, MountTransition }");
  return change(source,'  receiveMountTransition(request: MountMessageV1<"browser-actor-mount-transition">): Promise<void> { return this.hub.session.receiveMountTransition(request); }',
    `  receiveMountTransition(request: MountMessageV1<"browser-actor-mount-transition">): Promise<void> { return this.hub.session.receiveMountTransition(request); }
  offerFirstPaint(mount: MountTransition) { return this.hub.session.offerFirstPaint(mount); }
  acknowledgeFirstPaint(ack: MountPaintChallengeAckV1) { return this.hub.session.acknowledgeFirstPaint(ack); }`);
});
await edit(worker+"🟦️.ts",source => {
  source = change(source,"const MOUNT_AUTHORITY_ENABLED = false;","import { MOUNT_AUTHORITY_ENABLED } from './mount-authority-policy.ts';");
  source = change(source,'        if (current?.openClientInstanceId === request.clientInstanceId && current.browserActorReservation === reservation) post({ ...request, kind: "browser-actor-mount-transition-ack" });',
    `        if (current?.openClientInstanceId !== request.clientInstanceId || current.browserActorReservation !== reservation) return;
        post({ ...request, kind: "browser-actor-mount-transition-ack" });
        if (request.transition.type === "mount") {
          const challenge = reservation.offerFirstPaint(request.transition);
          if (challenge !== null) post(challenge);
        }`);
  return change(source,'    case "browser-actor-view-state": {',`    case "browser-actor-mount-paint-challenge-ack": {
      if (!MOUNT_AUTHORITY_ENABLED) break;
      const state = artifactState(request.scope.documentId, request.scope.spaceId);
      if (state?.openClientInstanceId !== request.clientInstanceId) break;
      const confirmed = state.browserActorReservation?.acknowledgeFirstPaint(request);
      if (confirmed) post(confirmed);
      break;
    }
    case "browser-actor-view-state": {`);
});

const input = await readFile(join(ticket,"bim-first-presentation-challenge.ts"),"utf8");
const firstPaint = change(input,'from "./bim-browser-paint-receipts";','from "./paint-receipts.ts";');
await save(messages+"first-presentation-challenge.ts",null,firstPaint + `
const presented = new WeakMap<object, BrowserFirstPaint>();

/** 🗃️ Retains challenges on their exact browser action mailbox owner. */
export function browserFirstPaintFor(actions: object, receipts: BrowserPaintReceipts): BrowserFirstPaint {
  let state = presented.get(actions);
  if (!state) {
    state = new BrowserFirstPaint(receipts);
    presented.set(actions, state);
  }
  return state;
}
`);
const receiptSource = await readFile(join(ticket,"bim-browser-paint-receipts.ts"),"utf8");
await edit(messages+"paint-receipts.ts",() => receiptSource);
const shellWorker = shell+"🧵️backbone-worker/🟦️.ts";
await edit(shellWorker,source => {
  source = 'import { browserFirstPaintFor, type MountPaintChallengeAckV1 } from "./🪟️browser-actor-messages/first-presentation-challenge.ts";\n' + source;
  source = change(source,'  const documentServiceInventoryRef',`  const postFirstPaintAck = useCallback((ack: MountPaintChallengeAckV1, actions: object): boolean => {
    const worker = backboneWorkerRef.current;
    if (!BROWSER_CONFIRMED_PAINT_ENABLED || !worker) return false;
    const runtimeKey = documentRuntimeKeyV1({ kind: "hub", dataClass: "persistedShared", ...ack.scope });
    const entry = openDocumentSessionsRef.current.get(runtimeKey);
    const retained = browserActorUiByRuntimeKeyRef.current.get(runtimeKey);
    if (!entry || !retained || retained.actions !== actions || entry.clientInstanceId !== ack.clientInstanceId ||
        retained.clientInstanceId !== ack.clientInstanceId || retained.activationGeneration !== ack.activationGeneration ||
        retained.verifiedSurfaceId !== ack.verifiedSurfaceId || entry.session.instanceId !== retained.sessionInstanceId) return false;
    try { worker.postMessage({ wire: encodeBackboneWorkerRequest(ack) }); return true; }
    catch { return false; }
  }, []);

  const documentServiceInventoryRef`);
  source = change(source,'      if (message.kind === "browser-actor-mount-paint") {',`      if (message.kind === "browser-actor-mount-paint" || message.kind === "browser-actor-mount-paint-challenge" ||
          message.kind === "browser-actor-mount-paint-challenge-confirmed") {`);
  source = change(source,'        if (browserPaintReceiptsFor(retained.actions).confirm(message)) setBrowserActorUiVersion(version => version + 1);',`        const receipts = browserPaintReceiptsFor(retained.actions);
        const presentation = browserFirstPaintFor(retained.actions, receipts);
        const changed = message.kind === "browser-actor-mount-paint" ? receipts.confirm(message) :
          message.kind === "browser-actor-mount-paint-challenge" ? presentation.offer(message) : presentation.confirm(message);
        if (changed) setBrowserActorUiVersion(version => version + 1);`);
  return change(source,"ensureBackboneWorker, bindBrowserActorMount\n","ensureBackboneWorker, bindBrowserActorMount, postFirstPaintAck\n");
});
await edit(messages+"captured-paint.ts",source => change(source,
  'originalPaint: OriginalPaint; isCurrent(): boolean',
  'originalPaint?: OriginalPaint; isCurrent?: () => boolean; confirmFirstPaint?: () => boolean'));
await edit(shell+"📋️panel-hosting/🟦️.tsx",source => {
  source = 'import { browserFirstPaintFor } from "../🧵️backbone-worker/🪟️browser-actor-messages/first-presentation-challenge.ts";\n'+source;
  source = change(source,'  const actorUiRef = core.browserActorUiByRuntimeKeyRef;',`  const actorUiRef = core.browserActorUiByRuntimeKeyRef;
  const postFirstPaintAck = core.postFirstPaintAck;`);
  source = change(source,`    return captureAppliedBrowserPaint(browserPaintReceiptsFor(actor), {
      scope: retained.scope,clientInstanceId: retained.clientInstanceId,verifiedSurfaceId: retained.verifiedSurfaceId,
      activationGeneration: retained.activationGeneration,instanceId: 0,
    }, acknowledged, store, ownsPresentation);
  }, [actorUiRef,actor,currentDocumentRuntimeKey,windowMountEvents,acknowledgedMountTransition]);`,
  `    const receipts = browserPaintReceiptsFor(actor);
    const owner = { scope: retained.scope, clientInstanceId: retained.clientInstanceId, verifiedSurfaceId: retained.verifiedSurfaceId,
      activationGeneration: retained.activationGeneration, instanceId: 0 };
    const revision = store.getRevisionSnapshot();
    const confirmFirstPaint = browserFirstPaintFor(actor, receipts).capture(owner, acknowledged, revision,
      () => ownsPresentation() && store.getRevisionSnapshot() === revision,
      ack => postFirstPaintAck(ack, actor));
    const painted = captureAppliedBrowserPaint(receipts, owner, acknowledged, store, ownsPresentation);
    return painted || confirmFirstPaint ? { ...painted, confirmFirstPaint } : undefined;
  }, [actorUiRef,actor,currentDocumentRuntimeKey,windowMountEvents,acknowledgedMountTransition,postFirstPaintAck]);`);
  return source;
});
await edit(shell+"📋️panel-hosting/🟠️mode-windows/🟦️.tsx",source => {
  const anchor = 'paintIsCurrent={paint?.isCurrent}';
  assert.equal(source.split(anchor).length,4);
  return source.replaceAll(anchor,anchor+' confirmFirstPaint={paint?.confirmFirstPaint}');
});
await edit(browser+"🗣️Interpreter/🟦️.tsx",source => {
  source = change(source,'useCallback, useContext, useMemo, type ReactNode','useCallback, useContext, useLayoutEffect, useMemo, type ReactNode');
  source = change(source,'originalPaint, paintIsCurrent, onAction,','originalPaint, paintIsCurrent, confirmFirstPaint, onAction,');
  source = change(source,'readonly paintIsCurrent?: () => boolean }','readonly paintIsCurrent?: () => boolean; readonly confirmFirstPaint?: () => boolean }');
  return change(source,'  const root = useUiDocumentRoot(store);',`  const root = useUiDocumentRoot(store);
  useLayoutEffect(() => {
    if (root !== null) confirmFirstPaint?.();
  }, [root, confirmFirstPaint]);`);
});

const result = JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes,parentPin,wirePin},null,2) + "\n";
await writeFile(join(out,"review.json"),result);
console.log(JSON.stringify({reviewSha256:sha(result),paths:changes.length}));
