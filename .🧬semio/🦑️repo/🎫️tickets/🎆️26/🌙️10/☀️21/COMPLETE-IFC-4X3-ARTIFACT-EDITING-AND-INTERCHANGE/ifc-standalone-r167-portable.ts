import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {app,panel,updates as earlier} from "./ifc-earlier-property-r166-overlay.ts";
import {preimage,specializedSelectionSource} from "./ifc-specialized-selection-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const before=readFileSync(app,"utf8"), panelBefore=readFileSync(panel,"utf8");
assert.equal(sha(before),preimage);
assert.equal(sha(panelBefore),"80e587c5224ca0b9d62977c1eccf81f054ec77c43c9b25f6a832e5cc68ba5c01");
assert.deepEqual([...earlier.keys()],[app,panel]);
const earlierApp=earlier.get(app)!, earlierPanel=earlier.get(panel)!;
assert.equal(sha(earlierApp),"63862bcb6c0cc2c3e38b570e287858be0a6609ceb87153461f1057f14661cb5a");
assert.equal(sha(earlierPanel),"0f2589cee17770766cde5d6d08b5540c74e6e02d303abe56be9a7ef5e3a2cec3");
let merged=specializedSelectionSource(earlierApp);
function replace(anchor:string,value:string):void {
  assert.equal(merged.split(anchor).length,2,"merge anchor "+anchor.slice(0,100));
  merged=merged.replace(anchor,value);
}
replace('import {createEarlierPropertyPanel}', 'import {createEarlierPropertyPanel,type EarlierPropertySwitch}');
replace('type EarlierSwitch=Parameters<typeof createEarlierPropertyPanel>[5] extends (intent:infer T)=>void?T:never;\n','');
replace('function requestEarlierPropertySwitch(intent:EarlierSwitch):void {++pickGeneration;const owner=model;if(!locale||!owner||diagnosticDialog.open)return;', 'function requestEarlierPropertySwitch(intent:EarlierPropertySwitch):void {const owner=model;if(!locale||!owner||diagnosticDialog.open)return;++pickGeneration;');
replace(
  '  if (model && model.source.edition !== "IFC4X3_ADD2") model.source.session.close();\n  updateAcceptedEdits(false);',
  '  earlierProperties.update(undefined, locale, true);\n  if (model && model.source.edition !== "IFC4X3_ADD2") model.source.session.close();\n  propertySelector.replaceChildren();\n  committedProperty = "";\n  reflectProperty(undefined);\n  dirtySelectionForms.clear();\n  updateAcceptedEdits(false);',
);
replace(
  '  if (!propertySelector.value) return undefined;\n  return model?.propertyById.get(BigInt(propertySelector.value));',
  '  const id = propertySelector.value;\n  return /^\\d+$/u.test(id) ? model.propertyById.get(BigInt(id)) : undefined;',
);
export const updates=new Map([[app,merged],[panel,earlierPanel]]);
export const plan=[...updates].map(([file,next])=>({file:relative(process.cwd(),file).split(sep).join("/"),before:sha(readFileSync(file,"utf8")),after:sha(next),bytes:Buffer.byteLength(next)}));
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc-standalone-specialized-drafts",files:plan},null,2));
