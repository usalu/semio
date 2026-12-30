import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {appFile,propertiesFile,htmlFile,pins,logicalAppSource,logicalPropertiesSource,logicalHtmlSource} from "./ifc-logical-overlay.ts";
import optionEdits from "./ifc-logical-viewport-option.json";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const updates=new Map<string,string>();
function localizedChoiceControl(source:string) {
  let app = logicalAppSource(source);
  for (const [before,after] of optionEdits) {
    assert.equal(app.split(before).length,2,before);
    app = app.replace(before,after);
  }
  return app;
}
const sources=[
  [appFile,pins.get(appFile)!,"e81865819e4fd20b75684f6ad455d36ec4e86a97d0347a7fbdb292f1e2732e92",localizedChoiceControl],
  [propertiesFile,pins.get(propertiesFile)!,"5d2787c78bc5647b22f14dd0a990f07370d572d8d9dbf8bb0e56871972e25088",logicalPropertiesSource],
  [htmlFile,pins.get(htmlFile)!,"cc04ee66bcd758a8ede58a32831f0c2d8c7a5ced139f377af9a0c6dfe6cb40a2",logicalHtmlSource],
] as const;
export const plan=sources.map(([path,before,after,transform])=>{
  const original=readFileSync(path,"utf8");
  assert.equal(digest(original),before,path);
  const updated=transform(original);
  assert.equal(digest(updated),after,path);
  updates.set(path,updated);
  return {file:relative(process.cwd(),path).split(sep).join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
if(import.meta.main) {
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-logical-properties",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
