import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, type BrowserActorActionOwnerV1, type BrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { ActionReservations } from "./bim-action-reservation";

type Row = {path:string;before:string|null;after:string};
const stage = new URL("./🗑️generated/bim-mount-action-custody-stage/",import.meta.url);
const receipt = readFileSync(new URL("review.json",stage));
const review = JSON.parse(receipt.toString()) as {changes:Row[];parentPin:string};
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes,"hex");
const source = (suffix: string) => {
  const row = review.changes.find(row => row.path.endsWith(suffix))!;
  const bytes = readFileSync(new URL(row.after,stage));
  expect(sha(bytes)).toBe(row.after);
  return bytes.toString("utf8");
};
const owner: BrowserActorActionOwnerV1 = {
  scope:{spaceId:"site",documentId:"bim"},verifiedSurfaceId:"surface",appChannelVersion:BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,
  activationGeneration:"2",instanceId:0,surfaceRevision:7,actionSequence:1,
};
const start = {operationId:"11",generation:"3"};
const token = {receiver:0,operation:11n,generation:3n,sequence:1,attempt:1};
const refusal = {...owner,kind:"browser-actor-action-result",outcome:"rejected",reason:"action-rejected",
  mutationCount:0,commit:null,hostEffects:[],historyPatches:[]} as const satisfies BrowserActorActionResultV1;
const mount = {session:"actor",type:"mount",sequence:1,windowId:"plan",kind:"plan",incarnation:"first"} as const;
const closing = {...mount,type:"close",sequence:2} as const;
const nextPaint = {...mount,sequence:3,incarnation:"next"};
const signal = new AbortController().signal;
const turn = () => new Promise(resolve => setImmediate(resolve));
const importTs = async (input: string) => import("data:text/javascript;base64," +
  Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(input)).toString("base64"));
const actualRegistry = async () => {
  const packageName = "@semio-tech/framework/browser-bundle/action-handoff";
  const code = source("📤️turn-effects/operation-completions.ts").replace(JSON.stringify(packageName),JSON.stringify(import.meta.resolve(packageName)));
  return (await importTs(code)).OperationCompletionRegistry;
};

test("the disabled Worker composes pre-turn admission, typed start and posted reply", () => {
  expect(sha(receipt)).toBe("5483560feede0dc1dde09e76eb5cdbe9a4daca41b51447af9a292f7fa1fe5d9c");
  expect(sha(readFileSync(new URL("../schedule-outline-disabled-mount-protocol/review.json",stage)))).toBe(review.parentPin);
  const worker = source("👷️worker/🟦️.ts");
  expect(worker).toContain("const MOUNT_AUTHORITY_ENABLED = false;");
  expect(worker).toContain("reservation.dispatchAction(action, clientInstanceId, MOUNT_AUTHORITY_ENABLED)");
  const dispatch = source("🎯️action-dispatch/🟦️.ts");
  expect(dispatch.indexOf("this.session.reserveMountAction(request")).toBeLessThan(dispatch.indexOf("await this.dispatchAdmitted(request"));
  const effects = source("📤️turn-effects/🟦️.ts");
  expect(effects.indexOf("pane.prepareStarted(owner")).toBeLessThan(effects.indexOf("operationCompletions.started"));
  expect(effects.indexOf("operationCompletions.started")).toBeLessThan(effects.indexOf("pane.retry(owner)"));
});

test("the staged Worker dispatch reserves the authored target before its first wait and releases a no-start refusal", async () => {
  const dispatch = source("🎯️action-dispatch/🟦️.ts").split("  async dispatchAction(")[1]!.split("  /** 🎯️ Applies one authenticated action")[0]!;
  const module = await importTs(`export default function make({parseBrowserActorActionRequestV1,browserActorAppCommandV1,browserActorActionDisposition}) {
    return class Dispatcher { async dispatchAction(${dispatch} };
  }`);
  const Dispatcher = module.default({
    parseBrowserActorActionRequestV1: (input: unknown) => input,
    browserActorAppCommandV1: () => ({ surfaceKey:"physical-plan", actionId:"bimOutlinePage",secondaryKind:"plan" }),
    browserActorActionDisposition: () => refusal,
  });
  const instance = new Dispatcher();
  const hold = Promise.withResolvers<BrowserActorActionResultV1>();
  const steps: unknown[] = [];
  instance.hub = { backbone: { assertDocumentOwnerCurrent: () => steps.push("owner") } };
  instance.addressesActivation = () => true;
  instance.session = {
    lease: { fields: () => ({ surface:{windowKindId:"default-model"} }) },
    reserveMountAction: (request: unknown,client: string,window: string,kind: string) => {
      steps.push(["reserve",request,client,window,kind]);
      return true;
    },
    finishMountDispatch: (request: unknown) => steps.push(["released",request]),
    mutationBarrier: {
      admit: () => ({ finish: (ok: boolean) => steps.push(["hold",ok]) }),
      invalidate: () => steps.push("invalidate"),
    },
  };
  instance.dispatchAdmitted = (request: unknown,_barrier: unknown,tracked: boolean) => {
    steps.push(["queued",request,tracked]);
    return hold.promise;
  };
  const request = {...owner,payload:{kind:"app-command"},originalPaint:{mount:{...mount,windowId:"physical-plan"},revision:7}};
  const pending = instance.dispatchAction(request,"client",true);
  expect(steps).toEqual(["owner",["reserve",request,"client","physical-plan","plan"],["queued",request,true]]);
  hold.resolve(refusal);
  expect(await pending).toBe(refusal);
  expect(steps.slice(-2)).toEqual([["released",request],["hold",true]]);
  steps.length = 0;
  await instance.dispatchAction(request,"client",false);
  expect(steps).toEqual([["queued",request,false],["hold",true]]);
});

for (const order of [["reply","ack"],["ack","reply"]]) {
  test("a posted refusal still drains its already-started pane operation after both crossings: " + order.join(", "), async () => {
    using db = new Database(":memory:");
    const oracle = db.query(`SELECT MAX(value='reply') OVER frames AND MAX(value='ack') OVER frames AS ready
      FROM json_each(?1) WINDOW frames AS (ORDER BY CAST(key AS INTEGER) ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)`);
    const milestones = oracle.all(JSON.stringify(order)) as {ready:number}[];
    const Registry = await actualRegistry();
    const child = {}, ack = {}, registry = new Registry();
    let retired = false;
    const queue = new ActionReservations<BrowserActorActionOwnerV1,typeof start>("actor",child,async () => { retired = true; },
      (action,started) => registry.waitForSettlement(child,action,started,signal));
    await queue.receiver.receive(mount);
    queue.receiver.paint(mount,7);
    const action = queue.reserve(child,owner,{mount,revision:7})!;
    const close = queue.receiver.receive(closing);
    expect(queue.reserve(child,owner,{mount,revision:7})).toBeNull();
    action.prepareStarted(owner,start);
    registry.started(child,owner,start,undefined,true,true);
    const held = action.retry(owner);
    action.finishUnstarted(owner);
    for (const [index,phase] of order.entries()) {
      if (phase === "reply") {
        expect(registry.markPosted(child,{...refusal,actionSequence:2})).toBeUndefined();
        await turn();
        expect(retired).toBe(false);
        expect(registry.markPosted(child,refusal)).toBeUndefined();
      } else {
        registry.observe(child,token,ack,"guest fault");
        registry.confirm(child,ack);
      }
      await turn();
      expect(retired).toBe(Boolean(milestones[index]!.ready));
    }
    await held;
    expect(await close).toEqual(closing);
    await queue.receiver.receive(nextPaint);
    expect(queue.receiver.paint(mount,7)).toBe(false);
  });
}

test("retiring the activation during a queued pane operation cannot acknowledge the close", async () => {
  const child = {};
  const queue = new ActionReservations("actor",child,async () => { throw Error("unexpected guest close"); },async () => {});
  await queue.receiver.receive(mount);
  queue.receiver.paint(mount,7);
  expect(queue.reserve(child,owner,{mount,revision:7})).not.toBeNull();
  const close = queue.receiver.receive(closing);
  queue.close();
  await expect(close).rejects.toThrow("owner retired");
  expect(queue.reserve(child,owner,{mount,revision:7})).toBeNull();
});
