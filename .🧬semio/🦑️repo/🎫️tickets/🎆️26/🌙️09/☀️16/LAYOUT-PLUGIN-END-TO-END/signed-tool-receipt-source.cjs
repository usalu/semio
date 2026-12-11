const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const ts = require("typescript");
const host = process.argv[2];
const file = path.join(host, "🛫️spawned-session/🟢️request-service-operation/🟦️.ts");
const source = fs.readFileSync(file, "utf8");
const start = source.indexOf("  const dispatchBrowserActorInvocation =");
const end = source.indexOf("  return { requestServiceOperation", start);
assert.ok(start > 0 && end > start);
const extracted = ts.transpileModule(source.slice(start, end) + "\nexports.dispatch = dispatchBrowserActorViewActivation;", { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText;
async function scenario(result, current = true, actionId = "setActiveTool") {
  const calls = [];
  const invocation = { address: { actionId, windowKindId: "blueprint" } };
  const view = { windowId: "blueprint", activeToolId: "rectangle" };
  const entry = { session: { pluginId: "layout", instanceId: 4 } };
  const stored = { getRevisionSnapshot: () => 3 };
  const actor = {
    identity: { instanceId: 0, windowKindId: "other-window" }, entry, current: () => current,
    retained: {
      windows: new Map([["blueprint", stored]]), scope: {spaceId:"test",documentId:"layout"}, verifiedSurfaceId: "signed-blueprint", activationGeneration: "4",
      actions: { dispatchCommand: async (owner, action, state) => {
        assert.equal(action, invocation); assert.equal(state, view);
        calls.push(["dispatch", owner.surfaceRevision, owner.verifiedSurfaceId, owner.activationGeneration, owner.instanceId]);
        return result;
      } },
    },
  };
  const api = {};
  vm.runInNewContext(extracted, {
    exports: api, useCallback: callback => callback, BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION: 25,
    SET_ACTIVE_TOOL_ACTION_ID: "setActiveTool", SET_ACTIVE_UTILITY_ACTION_ID: "setActiveUtility",
    core: { sealedInstancesRef:{current:{sealed:()=>false}}, sessionWorkRef:{current:{begin:()=>()=>calls.push(["release"])}} },
    captureBrowserActorEffectOwner: (owner, seq) => ({ owner, seq }),
    publishBrowserActorResult: async (owner, incoming, effectOwner) => {
      assert.equal(owner, actor); assert.equal(incoming, result); assert.equal(effectOwner.seq, 9);
      calls.push(["publish"]);
    },
    decodeBrowserActorHostEffectsV1: effects => effects,
  });
  const disposition = await Promise.resolve().then(() => api.dispatch(actor, invocation, view, 9)).then(value => value.outcome, error => String(error.message));
  return { disposition, calls };
}
(async () => {
  const base = { outcome: "guest-applied", hostEffects: [], mutationCount: 0, commit: null };
  const dispatched = ["dispatch",3,"signed-blueprint","4",0];
  const success = { disposition:"guest-applied",calls:[dispatched,["release"],["publish"]] };
  assert.deepEqual(await scenario(base), success);
  assert.deepEqual(await scenario({...base, hostEffects:[{notify:{message:"prior work"}}], mutationCount:1, commit:{operation:"3",revision:"4"}}), success);
  assert.deepEqual(await scenario({...base,hostEffects:[{setActiveTool:{toolId:"other"}}]}), {disposition:"signed activation published a recursive activation effect",calls:[dispatched,["release"]]});
  assert.deepEqual(await scenario(base,false), {disposition:"action-owner-mismatch: signed document owner retired",calls:[]});
  assert.deepEqual(await scenario(base,true,"unrelated"), {disposition:"signed activation requires a framework view activation action",calls:[]});
  console.log("Exact signed tool receipt passed five cases");
})().catch(error=>{console.error(error);process.exitCode=1;});
