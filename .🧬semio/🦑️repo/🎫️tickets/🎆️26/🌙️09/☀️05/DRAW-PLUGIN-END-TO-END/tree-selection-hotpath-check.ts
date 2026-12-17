/** ⚖️ Execute the exact original and staged Tree click callbacks with the real selection machine. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const ui = "🧰️framework/🔨️modules/🖱️ui/🧱️elements";
const load = (path: string) => import(pathToFileURL(resolve(ui, path)).href);
const {getTreeNextSelectionState} = await load("🌳️Tree/🎚️selection/🟦️.ts");
const {getTreeItemOrderedIds} = await load("🌳️Tree/🎨️chrome/🟦️.tsx");
const {interactionMergeFromModifiers} = await load("👻️PanelGhost/🟦️.tsx");

const ticket = import.meta.dir, manifest = JSON.parse(readFileSync(resolve(".cache/treehot/manifest.json"), "utf8"));
const original = readFileSync(manifest.path, "utf8"), staged = readFileSync(resolve(".cache/treehot/tree.tsx"), "utf8");
const sha = (source: string) => createHash("sha256").update(source).digest("hex");
assert.equal(sha(original), manifest.baseSha256); assert.equal(sha(staged), manifest.resultSha256);
const fixture = JSON.parse(readFileSync(resolve(ticket, "tree-selection-hotpath-fixture.json"), "utf8"));
const transpiler = new Bun.Transpiler({loader: "tsx"});
function compile(source: string) {
  const marker = "const handleSelectItem = reactHostPort.useCallback(";
  assert.equal(source.split(marker).length, 2);
  const start = source.indexOf(marker) + marker.length;
  const end = source.indexOf("\n    [itemItemsById, resolvedSections, sectionItemsById, selectionMode, updateSelection]", start);
  assert(end > start);
  const expression = source.slice(start, end).trim().replace(/,\s*$/, "");
  const js = transpiler.transformSync(`const extracted = ${expression};`, "tsx");
  return new Function("env", `with (env) { ${js}; return extracted; }`) as (env: Record<string, unknown>) => (event: unknown, item: unknown, section: unknown, path: string[]) => void;
}
const originalCallback = compile(original), stagedCallback = compile(staged);
function harness(factory: ReturnType<typeof compile>, test: any, sections: any[]) {
  const effects: unknown[] = []; let walks = 0;
  const env = {suppressPaletteClickRef: {current: false}, selectionStoreRef: {current: {getSelectedIds: () => test.selected}}, resolvedSections: sections, sectionItemsById: {}, itemItemsById: {}, selectionMode: test.mode, anchorIdRef: {current: test.anchor}, updateSelection: (ids: string[]) => effects.push({update: ids}), interactionMergeFromModifiers, getTreeNextSelectionState, getTreeItemOrderedIds: (...args: Parameters<typeof getTreeItemOrderedIds>) => {walks++; return getTreeItemOrderedIds(...args);}};
  const callback = factory(env), item = {id: test.target, onClick: (_event: unknown, activation: unknown) => effects.push({activation})};
  const event = {shiftKey: false, metaKey: false, ctrlKey: false, altKey: false, ...test.mods};
  return {run: () => callback(event, item, {id: "section"}, ["path"]), effects, env, walks: () => walks};
}
for (const test of fixture.cases) {
  const before = harness(originalCallback, test, fixture.sections), after = harness(stagedCallback, test, fixture.sections);
  before.run(); after.run();
  assert.deepEqual(after.effects, before.effects, test.name); assert.equal(after.env.anchorIdRef.current, before.env.anchorIdRef.current, test.name);
  assert.deepEqual(after.effects, [{update: test.expected}, {activation: {path: ["path"], selectedIds: test.expected, sectionId: "section"}}], test.name);
  assert.equal(after.env.anchorIdRef.current, test.expectedAnchor, test.name); assert.equal(before.walks(), 1); assert.equal(after.walks(), test.walks, test.name);
}
let matrix = 0;
for (const mode of ["single", "multiple"]) for (const mods of [{}, {metaKey:true}, {ctrlKey:true}, {shiftKey:true}, {shiftKey:true,metaKey:true}]) for (const selected of [[], ["a"], ["a","c"], ["a","a","unknown"]]) for (const anchor of [undefined, "a", "missing"]) for (const target of ["a", "b", "d", "outside"]) {
  const test = {mode, mods, selected, anchor, target};
  const before = harness(originalCallback, test, fixture.sections), after = harness(stagedCallback, test, fixture.sections);
  before.run(); after.run(); assert.deepEqual(after.effects, before.effects, JSON.stringify(test)); assert.equal(after.env.anchorIdRef.current, before.env.anchorIdRef.current, JSON.stringify(test)); assert.equal(after.walks(), Number(mode === "multiple" && mods.shiftKey === true)); matrix += 1;
}
const blocked = harness(stagedCallback, fixture.cases[0], fixture.sections); blocked.env.suppressPaletteClickRef.current = true; blocked.run(); assert.equal(blocked.walks(), 0); assert.deepEqual(blocked.effects, []); assert.equal(blocked.env.suppressPaletteClickRef.current, false);
const item = (id: string, items?: unknown[]) => ({id, ...(items ? {items} : {})});
const wide = [{id:"section",items:Array.from({length:5000},(_,i)=>item(`wide-${i}`))}];
let branch: any = item("deep-499"); for (let i=498; i>=0; i--) branch=item(`deep-${i}`,[branch]); const deep=[{id:"section",items:[branch]}];
const timings: Record<string, unknown> = {};
for (const [name, sections, target] of [["wide-5000",wide,"wide-4999"],["deep-500",deep,"deep-499"]] as const) {
  const test = {mode:"multiple", selected:[], anchor:undefined, target, mods:{}};
  const measure = (factory: ReturnType<typeof compile>) => {const h=harness(factory,test,sections); for(let i=0;i<20;i++)h.run(); const start=performance.now(); for(let i=0;i<200;i++)h.run(); return {ms: Math.round((performance.now()-start)*100)/100, walks:h.walks()};};
  const before=measure(originalCallback), after=measure(stagedCallback); assert.equal(before.walks,220); assert.equal(after.walks,0); timings[name]={before,after};
}
console.log(JSON.stringify({cases:fixture.cases.length,matrix,suppressed:true,timings}));
