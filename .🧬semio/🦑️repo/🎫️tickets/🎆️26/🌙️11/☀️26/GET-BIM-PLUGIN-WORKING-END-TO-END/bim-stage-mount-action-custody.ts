import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const ticket = import.meta.dirname;
const generated = join(ticket,"🗑️generated");
const parent = join(generated,"schedule-outline-disabled-mount-protocol");
const parentPin = "fe4c9c998be0d643d05f5d5426698e5edd7dcfb547813dd03139933299201454";
const rootPin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const prefix = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/";
const actor = "🧷️actor-reservation/";
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes,"hex");
const receipt = await readFile(join(parent,"review.json"));
const rooted = await readFile(join(generated,"bim-candidate-source-1625.json"));
assert.equal(sha(receipt),parentPin);
assert.equal(sha(rooted),rootPin);
const { root } = JSON.parse(rooted.toString());
const parentPaths = new Map<string,string>(JSON.parse(receipt.toString()).changes.map((row: {path:string;after:string}) => [row.path,row.after]));
const out = join(generated,"bim-mount-action-custody-stage");
await mkdir(out,{recursive:true});
const changes: {path:string;before:string|null;after:string;source:"object";stage:"host"}[] = [];

/** 🧰️ Selects the exact source file from its retained parent. */
async function load(path: string, pin: string) {
  const key = parentPaths.get(prefix + path);
  const bytes = await readFile(key ? join(parent,key) : join(root,prefix,path));
  assert.equal(sha(bytes),pin,path);
  return bytes.toString();
}

/** 🧷️ Changes one verified source anchor. */
function change(source: string, anchor: string, replacement: string) {
  assert.equal(source.split(anchor).length,2,anchor);
  return source.replace(anchor,replacement);
}

/** 🗃️ Stages a parsed immutable Worker source object. */
async function save(file: string, pin: string | null, source: string) {
  new Bun.Transpiler({loader:"ts"}).transformSync(source);
  const after = sha(source);
  await writeFile(join(out,after),source);
  changes.push({path:prefix+file,before:pin,after,source:"object",stage:"host"});
}

const reservations = actor + "🗃️state/mount-action-reservations.ts";
await assert.rejects(readFile(join(root,prefix,reservations)),{code:"ENOENT"});
const input = await readFile(join(ticket,"bim-action-reservation.ts"),"utf8");
const custody = change(input,`import { MountReceiver } from './bim-mount-receiver';
import type { MountTransition } from './bim-mount-ingress';`,
  'import { MountReceiver, type MountTransition } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";');
await save(reservations,null,custody);

const statePath = actor + "🗃️state/🟦️.ts";
const statePin = "01dd501e9d4dc4145f33d35a1697f03c89b678193b5691b957a005202ce116e1";
let state = await load(statePath,statePin);
state = 'import { ActionReservations, type ActionReservation } from "./mount-action-reservations.ts";\n' + state;
state = change(state,'import { MountReceiver, MountAdmissionError,','import { type MountReceiver, MountAdmissionError,');
state = change(state,'import type { BrowserActorActionResultV1, BrowserActorClaimedDownloadOfferV1, BrowserActorOperationCompletionV1 }',
  'import type { BrowserActorActionOwnerV1, BrowserActorActionRequestV1, BrowserActorActionResultV1, BrowserActorClaimedDownloadOfferV1, BrowserActorOperationCompletionV1, BrowserActorOperationStartV1 }');
state = change(state,'  private mountReceiver: MountReceiver | null = null;', `  private mountActions: ActionReservations<BrowserActorActionOwnerV1, {child: DocumentBrowserActorChild; started: BrowserActorOperationStartV1}> | null = null;
  private readonly mountActionOwners = new WeakMap<BrowserActorActionOwnerV1, ActionReservation<BrowserActorActionOwnerV1, {child: DocumentBrowserActorChild; started: BrowserActorOperationStartV1}>>();`);
state = change(state,'      this.operationCompletions.close();','      this.mountActions?.close();\n      this.operationCompletions.close();');
state = change(state,`    if (this.mountReceiver === null) {
      this.mountOwnerChild = child;
      this.mountReceiver = new MountReceiver(request.transition.session, async () => { throw Error("mount settlement unavailable"); });
    }
    if (this.mountOwnerChild !== child) throw Error("mount child retired");
    await this.mountReceiver.receive(request.transition);`, `    if (this.mountActions === null) {
      this.mountOwnerChild = child;
      this.mountActions = new ActionReservations(request.transition.session, child,
        async () => { throw Error("guest mount settlement unavailable"); },
        (owner, operation) => this.operationCompletions.waitForSettlement(operation.child, owner, operation.started, this.abort.signal));
    }
    if (this.mountOwnerChild !== child) throw Error("mount child retired");
    await this.mountActions.receiver.receive(request.transition);`);
state = change(state,'return child !== null && this.ownsCurrentChild(child) ? this.mountReceiver : null;',
  'return child !== null && this.ownsCurrentChild(child) ? this.mountActions?.receiver ?? null : null;');
state = change(state,'  private ownsCurrentChild(child: DocumentBrowserActorChild): boolean {', `  reserveMountAction(request: BrowserActorActionRequestV1, clientInstanceId: string | undefined, windowId: string, kind: string): boolean {
    const child = this.mountOwnerChild;
    const paint = request.originalPaint;
    if (child === null || !this.ownsCurrentChild(child) || clientInstanceId === undefined ||
        this.artifact.openClientInstanceId !== clientInstanceId || !paint ||
        paint.mount.windowId !== windowId || paint.mount.kind !== kind) return false;
    const reservation = this.mountActions?.reserve(child, request, paint);
    if (!reservation) return false;
    this.mountActionOwners.set(request, reservation);
    return true;
  }

  mountActionCurrent(request: BrowserActorActionRequestV1): boolean {
    const paint = request.originalPaint;
    return !!paint && this.mountActionOwners.has(request) &&
      this.mountPaintReceiver()?.admits(paint.mount, paint.revision) === true;
  }

  mountActionReservation(owner: BrowserActorActionOwnerV1) {
    return this.mountActionOwners.get(owner);
  }

  finishMountDispatch(owner: BrowserActorActionOwnerV1): void {
    const reservation = this.mountActionOwners.get(owner);
    this.mountActionOwners.delete(owner);
    reservation?.finishUnstarted(owner);
  }

  private ownsCurrentChild(child: DocumentBrowserActorChild): boolean {`);
await save(statePath,statePin,state);

const dispatchPath = actor + "🎯️action-dispatch/🟦️.ts";
const dispatchPin = "b4335bd90154998920d67909bb13076be045bd1d8d83178bcc8b1864454ddd71";
let dispatch = await load(dispatchPath,dispatchPin);
dispatch = change(dispatch,'async dispatchAction(raw: BrowserActorActionRequestV1, clientInstanceId?: string): Promise<BrowserActorActionResultV1> {\n    const hold', `async dispatchAction(raw: BrowserActorActionRequestV1, clientInstanceId?: string, mountAuthorityEnabled = false): Promise<BrowserActorActionResultV1> {
    const request = parseBrowserActorActionRequestV1(raw);
    let tracked = false;
    if (mountAuthorityEnabled && request.payload.kind === "app-command") {
      try {
        const fields = this.session.lease.fields();
        const command = browserActorAppCommandV1(request, fields, this.session.windowKeys);
        if (command.actionId === "bimOutlinePage") {
          this.hub.backbone.assertDocumentOwnerCurrent();
          tracked = this.addressesActivation(request, fields) &&
            this.session.reserveMountAction(request, clientInstanceId, command.surfaceKey, command.secondaryKind ?? command.surfaceKey);
          if (!tracked) return browserActorActionDisposition(request, "rejected", 0, null, [], "action-owner-mismatch");
        }
      } catch {
        return browserActorActionDisposition(request, "rejected", 0, null, [], "action-owner-mismatch");
      }
    }
    const hold`);
dispatch = change(dispatch, '    if (hold === null) return browserActorActionDisposition(raw, "rejected", 0, null, [], "action-busy");',
  '    if (hold === null) {\n      if (tracked) this.session.finishMountDispatch(request);\n      return browserActorActionDisposition(raw, "rejected", 0, null, [], "action-busy");\n    }');
dispatch = change(dispatch,'await this.dispatchAdmitted(raw, hold);','await this.dispatchAdmitted(request, hold, tracked);');
dispatch = change(dispatch,'    } finally { hold.finish(confirmed); }',
  '    } finally {\n      if (tracked) this.session.finishMountDispatch(request);\n      hold.finish(confirmed);\n    }');
dispatch = change(dispatch,`  private async dispatchAdmitted(raw: BrowserActorActionRequestV1, hold: ActorMutationHoldV1): Promise<BrowserActorActionResultV1> {
    const request = parseBrowserActorActionRequestV1(raw);`,
  '  private async dispatchAdmitted(request: BrowserActorActionRequestV1, hold: ActorMutationHoldV1, tracked: boolean): Promise<BrowserActorActionResultV1> {');
dispatch = change(dispatch,'        if (!this.addressesActivation(request, fields) || !painted) throw new Error("action-owner-mismatch");',
  '        if (!this.addressesActivation(request, fields) || !painted || tracked && !this.session.mountActionCurrent(request)) throw new Error("action-owner-mismatch");');
dispatch = change(dispatch,'{ accounting: hold, ...(request.operationCompletion === true ? { owner: request } : {}), selectionRequested:', 
  '{ accounting: hold, ...(request.operationCompletion === true ? { owner: request } : tracked ? { accountingOwner: request } : {}), selectionRequested:');
await save(dispatchPath,dispatchPin,dispatch);

const effectsPath = actor + "📤️turn-effects/🟦️.ts";
const effectsPin = "ff6f2d3c8aee04a0995b3416a8ff9577fa5c28f2ca4a939999e85006c09ba6ac";
let effects = await load(effectsPath,effectsPin);
effects = change(effects,`        const hold = mode.accounting?.hold();
        const owner = mode.owner ?? mode.accountingOwner;
        if (owner !== undefined) {
          try { this.session.operationCompletions.started(source.child, owner, started, hold, mode.owner !== undefined); }`,
`        const owner = mode.owner ?? mode.accountingOwner;
        const pane = owner && this.session.mountActionReservation(owner);
        if (owner && pane) pane.prepareStarted(owner, { child: source.child, started });
        const hold = mode.accounting?.hold();
        if (owner !== undefined) {
          try {
            this.session.operationCompletions.started(source.child, owner, started, hold, mode.owner !== undefined, pane !== undefined);
            if (pane) void pane.retry(owner).catch(() => this.session.mutationBarrier.invalidate());
          }`);
await save(effectsPath,effectsPin,effects);

const completionPath = actor + "📤️turn-effects/operation-completions.ts";
const completionPin = "c3cf411cdf01c834fe9eb42865b8f9d05d175e10b132815e5d14fefab8ed8a37";
let completions = await load(completionPath,completionPin);
completions = change(completions,'notify: boolean; reads?', 'notify: boolean; paneCustody: boolean; reads?');
completions = change(completions,'hold?: ActorMutationHoldV1, notify = true): void {','hold?: ActorMutationHoldV1, notify = true, paneCustody = false): void {');
completions = change(completions,'emitted: false, hold, notify });','emitted: false, hold, notify, paneCustody });');
completions = change(completions,'        this.births.delete(id);\n        birth.reads?.abort();', `        if (birth.paneCustody) {
          birth.notify = false;
          birth.posted = true;
          this.completion(birth);
          continue;
        }
        this.births.delete(id);
        birth.reads?.abort();`);
await save(completionPath,completionPin,completions);

const facade = actor + "🟦️.ts";
const facadePin = "37f7528c79c67c105198d2818169c2f01b69f99b8ddf89c09b8354236697de0a";
let route = await load(facade,facadePin);
route = change(route,'dispatchAction(raw: BrowserActorActionRequestV1, clientInstanceId?: string): Promise<BrowserActorActionResultV1> {\n    return this.hub.actions.dispatchAction(raw, clientInstanceId);',
  'dispatchAction(raw: BrowserActorActionRequestV1, clientInstanceId?: string, mountAuthorityEnabled = false): Promise<BrowserActorActionResultV1> {\n    return this.hub.actions.dispatchAction(raw, clientInstanceId, mountAuthorityEnabled);');
await save(facade,facadePin,route);

const worker = "🟦️.ts";
const workerPin = "617b73f1d109808bf1673173a271359f760962b6663ffe65b555bba6281851ca";
let entry = await load(worker,workerPin);
assert.ok(entry.includes("const MOUNT_AUTHORITY_ENABLED = false;"));
entry = change(entry,'await reservation.dispatchAction(action, clientInstanceId)', 'await reservation.dispatchAction(action, clientInstanceId, MOUNT_AUTHORITY_ENABLED)');
await save(worker,workerPin,entry);

const review = JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes,parentPin,rootPin},null,2) + "\n";
await writeFile(join(out,"review.json"),review);
console.log(JSON.stringify({reviewSha256:sha(review),paths:changes.length}));
