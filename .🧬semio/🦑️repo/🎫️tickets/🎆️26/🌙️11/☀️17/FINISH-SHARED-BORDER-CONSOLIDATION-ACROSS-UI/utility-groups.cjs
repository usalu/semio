const fs = require("node:fs");
const path = require("node:path");
const ts = require("typescript");
const assert = require("node:assert/strict");
const Ajv = require("ajv");
const read = file => fs.readFileSync(file, "utf8");
const fixture = file => JSON.parse(read(file));
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const helpers = root + "/🛠️ShellHelpers";
const tree = root + "/🎛️UtilityTree";
const palette = fixture(tree + "/🧪️tests/🧫️fixtures/📐️bounded-palette/🔣️.json");
const roster = fixture(helpers + "/🧪️tests/🧫️fixtures/🧰️utility-roster.json");
function functions(file, names, context = {}) {
  const src = ts.createSourceFile(file,read(file),ts.ScriptTarget.Latest);
  assert.deepEqual(src.parseDiagnostics.map(d => d.messageText), []);
  const body = src.statements.filter(s => ts.isFunctionDeclaration(s) && names.includes(s.name.text)).map(s => s.getText(src)).join("\n");
  const js = ts.transpileModule(body,{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText;
  return Function("exports",...Object.keys(context),js+"\nreturn {"+names.join(",")+"}")({},...Object.values(context));
}
const groupCase=fixture("🧰️framework/🔨️modules/🛂️manifest/🧫️fixtures/🧰️utility-group-label.json");
const deps={SHELL_LOCALES:["en","de"],EMPTY_APP_LABELS_OVERLAY:{groupLabels:{},utilityLabels:{}},UI_TERMINOLOGY_NATIVE:"native",SET_ACTIVE_UTILITY_ACTION_ID:"setActiveUtility",ribbonParentLabel:()=>null,...functions(root+"/🏛️ShellHost/📣️replay-refusal/🟦️.ts",["localizedLabelTextV1"]),...functions(helpers+"/🏷️labels/🟦️.tsx",["resolveAppLabel"])};
Object.assign(deps,functions(helpers+"/🏷️labels/🗺️manifest.ts",["resolveManifestLabel"],deps),functions("🧰️framework/🔨️modules/🎯️action-bus/🟦️.ts",["deriveUtilityNodes"],deps));
const {resolveUtilityNodes}=functions(helpers+"/🌳️tree-windows/🟦️.tsx",["resolveUtilityNodes","resolveUtilities","resolveUtilityGroupLabel","utilityDefinitionToSpec","tagSetActiveUtilityWindow"],deps);
const app={controllerId:"draw",utilities:groupCase.utilities,utilityGroups:{}};
const kind={utilities:app.utilities.map(u=>u.id)};
for(const locale of ["en","de","de-CH",""]){
 const label=groupCase.groupLabel[locale.split("-")[0]]??Object.values(groupCase.groupLabel).join(" | ");
 const check=(kind,app,overlay,expected)=>{
  const nodes=resolveUtilityNodes(app,kind,null,"board.copy",overlay,"native",locale,17);
  if(!kind.utilities.length){assert.deepEqual(nodes,[]);return}
  if(kind.utilities.length===1){
   assert.equal(nodes.length,1);
   assert.equal(nodes[0].kind,"toggle");
   assert.deepEqual(nodes[0].onChange.args,{windowId:"board.copy",expectedGeneration:17,utilityId:kind.utilities[0]});
   return;
  }
  assert.equal(nodes[0].label,expected);
  assert.deepEqual(nodes[0].children.map(c=>c.onChange.args),kind.utilities.map(utilityId=>({utilityId,windowId:"board.copy",expectedGeneration:17})));
 };
 check(kind,app,undefined,label);
 check({utilities:[]},app,undefined,"");
 check({utilities:["line"]},app,undefined,label);
 check({utilities:["line","other"]},{...app,utilities:[...app.utilities,{...app.utilities[0],id:"other"}]},undefined,label);
 check(kind,{...app,utilities:app.utilities.map(({groupLabel,...u})=>u),utilityGroups:{shapes:app.utilities[1].groupLabel}},undefined,label);
 check(kind,app,{groupLabels:{shapes:"Custom"},utilityLabels:{}},"Custom");
}
console.log("Passed window-local utility labels, scopes, overrides and generations");
