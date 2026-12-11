const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const ts = require("typescript");
const host = process.argv[2];
const file = path.join(host, "🖱️shell-actions/🧭️input-funnel/🟦️.ts");
const source = fs.readFileSync(file, "utf8");
const anchor = source.indexOf('    if (action.action === RECORD_TUTORIAL_ACTION_ID)');
const begin = source.indexOf("\n\n", anchor);
const end = source.indexOf("    completeIntroductionInteraction", begin);
assert.ok(anchor > 0 && end > begin);
const chunk = "async function input() {" + source.slice(begin, end) + "\nreturn 'forwarded';\n}";
const tree = ts.createSourceFile("tutorial-input.ts", chunk, ts.ScriptTarget.Latest, true);
const shorthand = new Set();
function fields(node) {
  if (ts.isShorthandPropertyAssignment(node)) shorthand.add(node.name.text);
  ts.forEachChild(node, fields);
}
fields(tree);
const js = ts.transpileModule(chunk, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;

async function scenario(id, mode) {
  const events = [];
  const tutorialRunRef = { current: {} };
  const recorder = { recordEvent: event => events.push("recorded:" + event.action) };
  const tutorialRecorderRef = { current: recorder };
  const ports = {
    ...Object.fromEntries([...shorthand].map(name => [name, undefined])),
    core: { tutorialRunRef, dispatchBrowserActorViewActivation: () => {} },
    action: { action: id, args: {} },
    entry: { provenance: { origin: mode === "driven" ? "tutorial" : "user" } },
    tutorialPlayingRef: { current: true }, tutorialDrivenRef: { current: mode === "driven" },
    tutorialRecordingRef: { current: true }, tutorialRecorderRef,
    TUTORIAL_RECORDING_EXCLUDED_ACTION_IDS: new Set(),
    SET_ACTIVE_TOOL_ACTION_ID: "setActiveTool", SET_ACTIVE_UTILITY_ACTION_ID: "setActiveUtility", NOTE_WORLD_NAVIGATION_ACTION_ID: "note",
    dispatch: event => { if (event.type === "SET_TUTORIAL_DEVIATED") events.push("deviated"); },
    applied: () => "applied",
  };
  const activate = async ({ applied }) => {
    await Promise.resolve();
    events.push("guest:" + mode);
    if (mode === "refused") return "refused";
    if (mode === "replaced") {
      tutorialRunRef.current = {};
      tutorialRecorderRef.current = { recordEvent: () => events.push("wrong-recorder") };
    }
    return applied();
  };
  ports.handleSetActiveToolAction = activate;
  ports.handleSetActiveUtilityAction = activate;
  const run = new Function(...Object.keys(ports), js + "\nreturn input();");
  return [await run(...Object.values(ports)), events];
}
(async () => {
  for (const id of ["setActiveTool","setActiveUtility"]) {
    assert.deepEqual(await scenario(id,"refused"), ["refused",["guest:refused"]]);
    assert.deepEqual(await scenario(id,"accepted"), ["applied",["guest:accepted","deviated","recorded:" + id]]);
    assert.deepEqual(await scenario(id,"replaced"), ["applied",["guest:replaced"]]);
    assert.deepEqual(await scenario(id,"driven"), ["applied",["guest:driven"]]);
  }
  assert.deepEqual(await scenario("canvasPointerDown","accepted"), ["forwarded",["deviated","recorded:canvasPointerDown"]]);
  console.log("Exact React tutorial ordering passed nine direct activation cases");
})().catch(error => { console.error(error); process.exitCode = 1; });
