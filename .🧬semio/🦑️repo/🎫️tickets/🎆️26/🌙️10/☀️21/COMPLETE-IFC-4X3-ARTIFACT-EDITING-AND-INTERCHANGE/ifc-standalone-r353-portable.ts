/** 📦 Marks retained earlier-edition property drafts stale after an unrelated accepted edit. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

function once(source:string,before:string,after:string):string{
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,()=>after);
}
const panel=resolve(prototype,"earlier-property-panel.ts");
const standalone=resolve(prototype,"../../../../..","🔎️details/✏️edit/column-depth-lexeme.ts");
const before=existsSync(standalone)?new Map<string,string>():
  (await import("./ifc-standalone-r352-portable.ts")).updates;
export const updates=new Map(before);
let source=updates.get(panel)??readFileSync(panel,"utf8");
source=once(source,'stale:"Selection or revision changed. Inspect again.",',
  'stale:"Selection or revision changed. Inspect again.",staleDraft:"Model changed. Your draft is retained. Inspect properties to refresh.",');
source=once(source,'stale:"Auswahl oder Version geändert. Erneut prüfen.",',
  'stale:"Auswahl oder Version geändert. Erneut prüfen.",staleDraft:"Das Modell wurde geändert. Ihr Entwurf bleibt erhalten. Untersuchen Sie die Eigenschaften erneut.",');
source=once(source,'const querying = phase === "querying";',
  'const querying = phase === "querying";\n  const staleDraft=phase==="stale"&&revision===undefined&&rows.length>0;');
source=once(source,'selector.disabled=locked||pending||!text;','selector.disabled=locked||pending||!text||staleDraft;');
source=once(source,'previous.disabled=locked||pending||page===0;next.disabled=locked||pending||',
  'previous.disabled=locked||pending||staleDraft||page===0;next.disabled=locked||pending||staleDraft||');
source=once(source,'value.value=draft;number.value=draft;boolean.value=draft;',
  'if(value.value!==draft)value.value=draft;if(number.value!==draft)number.value=draft;if(boolean.value!==draft)boolean.value=draft;');
source=once(source,'phase==="stale"?text.stale:','phase==="stale"?(staleDraft?text.staleDraft:text.stale):');
source=once(source,' const hasDraft=()=>',' const markStale=()=>{\n  if(disposed||!rows.length)return;\n  cancelActive();revision=undefined;eligible="";typeCount=undefined;forkMode=false;phase="stale";render();\n };\n const hasDraft=()=>');
source=once(source,'return {update,inspect,invalidate,dispose,hasDraft,draftState};',
  'return {update,inspect,invalidate,markStale,dispose,hasDraft,draftState};');
updates.set(panel,source);

let view=updates.get(app)??readFileSync(app,"utf8");
const prior=view.split("\n").find(line=>line.includes('earlierProperties.hasDraft()||(change.kind==="type-property"'));
assert.ok(prior);
const revised="  if(model===current){\n    const handled=\"kind\" in change&&(\n      change.kind===\"type-property\"&&command.kind===\"setPrivateTypeLabel\"||\n      change.kind===\"property\"&&command.kind===\"setPrivateLabel\"||\n      change.kind===\"property-scalar\"&&command.kind===\"setPrivateScalar\"\n    );\n    if(!handled){\n      const retainDraft=\"kind\" in change&&(\n        change.kind===\"material-name\"||change.kind===\"type-material\"||change.kind===\"material-replacement\"||\n        change.kind===\"column-depth\"||change.kind===\"wall-depth\"\n      )&&earlierProperties.hasDraft();\n      if(retainDraft)earlierProperties.markStale();\n      else earlierProperties.invalidate();\n    }\n  }";
view=once(view,prior,revised);
updates.set(app,view);

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-retained-property-revision",updates,plan,planFile:"ifc-standalone-r353-plan.json",
});
