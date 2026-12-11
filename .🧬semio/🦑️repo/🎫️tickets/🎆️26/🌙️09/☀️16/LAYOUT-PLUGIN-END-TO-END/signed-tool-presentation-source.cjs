const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const ts = require("typescript");
const host = process.argv[2];
const file = path.join(host, "🛫️spawned-session/🟢️request-service-operation/🟦️.ts");
const source = fs.readFileSync(file, "utf8");
const start = source.indexOf("  const publishBrowserActorResult =");
const end = source.indexOf("  const dispatchBrowserActorInvocation =", start);
assert.ok(start > 0 && end > start);
const extracted = ts.transpileModule(source.slice(start, end) + "\nexports.publish = publishBrowserActorResult;", { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText;

async function scenario(presented, live = true) {
  const calls = [];
  const session = { pluginId: "layout", instanceId: 4, app: { id: "editor" }, viewState: {} };
  const entry = { session };
  const effects = [{ notify: { message: "Earlier queued work completed" } }];
  const api = {};
  vm.runInNewContext(extracted, {
    exports: api,
    useCallback: callback => callback,
    core: { isCurrentEffectOwner: () => true, applyHostEffectsRef: { current: async (decoded, target) => {
      assert.equal(decoded, effects);
      assert.equal(target, session);
      calls.push("effects");
    } } },
    shellStateRef: { current: { pluginRuntime: { session } } },
    parsePanelState: () => undefined,
    sameBrowserActorProgramV1: (left, right) => left === right,
    decodeBrowserActorHostEffectsV1: () => effects,
    decodePackWire: bytes => Array.from(bytes),
    applyHistoryPatch: (patch, loading, target) => {
      assert.equal(patch.join(","), "5,7");
      assert.equal(loading, false);
      assert.equal(target.instanceId, 4);
      calls.push("history");
    },
    browserActorWindowConfigDispatchUiScopeV1: () => ({kind:"full"}),
  });
  const result = await api.publish({ entry, current: () => live }, { hostEffects: [[1]], historyPatches: [[5,7]] }, {}, "setActiveTool", () => presented)
    .then(() => "settled", error => error.message);
  return [result, calls];
}
(async () => {
  assert.deepEqual(await scenario(true), ["settled", ["history", "effects"]]);
  assert.deepEqual(await scenario(false), ["settled", ["history"]]);
  assert.deepEqual(await scenario(true,false), ["action-owner-mismatch: signed document owner retired", []]);
  console.log("Exact signed presentation preserves owned history without applying retired presentation effects");
})().catch(error=>{console.error(error);process.exitCode=1;});
