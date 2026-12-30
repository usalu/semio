import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {releaseEditorSourcePins} from "./editor-release-source";
const ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
const old=readFileSync(join(ticket,"jack-current-source-pins-v4.json"));assert.equal(sha(old),"bf90dcfc847a9c1eeb81c8b3691422c2f8cd00385c3a3967deb204b1a2707b20");
const pins=JSON.parse(old.toString()) as Record<string,string>,next:Record<string,string>={};let changed=0;
const workerPin="c3bd2b0adf07ac9c57a765f4e91f64bef4a608c1efc38c56ddc21a944a1c2988",stagePin="05bd757a9a4bf5aea11728625a5291d53862125abbb092c6c843e85ebe3263e0";
for(const [path,digest] of Object.entries(pins)){
 if(path.startsWith("nr/")){
  assert.equal(sha(readFileSync(join(generated,path))),digest,path);
  const name="nr5/"+path.slice(3),actual=sha(readFileSync(join(generated,name)));
  const expected=path==="nr/stage.json"?stagePin:path.endsWith("👷️worker/🎟️turn/🧪️tests/🦀️.rs")?workerPin:digest;
  assert.equal(actual,expected,path);
  if(actual!==digest)changed++;
  next[name]=actual;continue;
 }
 if(!path.startsWith("md/")){next[path]=digest;continue}
 assert.equal(sha(readFileSync(join(generated,path))),digest,path);
 const name=releaseEditorSourcePins.stage+"/"+path.slice(3),actual=sha(readFileSync(join(generated,name)));
 if(path==="md/stage.json")assert.equal(actual,releaseEditorSourcePins.manifest);
 if(name.endsWith("🏷️text/🦀️.rs"))assert.equal(actual,releaseEditorSourcePins.canvas);
 if(actual!==digest){changed++;assert(name.endsWith("stage.json")||name.endsWith("🔤️text-geometry/🦀️.rs")||name.endsWith("🏷️text/🦀️.rs"),name)}
 next[name]=actual;
}
assert.equal(changed,5);const pinBytes=JSON.stringify(Object.fromEntries(Object.entries(next).sort(([a],[b])=>a.localeCompare(b,"en"))),null,2)+"\n",pin=sha(pinBytes);
let text=readFileSync(join(ticket,"compose-current-jack-release.ts"),"utf8");
const replace=(a:string,b:string)=>{assert.equal(text.split(a).length,2,a);text=text.replace(a,b)};
replace('import { requireFrameworkNativeEvidenceRecord, verifyFrameworkLiveEvidence } from "./framework-live-evidence.mjs";','import { cancellationStage, requireCurrentCancellationCutV1 } from "./current-cancellation-cut";\nimport {releaseEditorSourcePins,requireCurrentEditorCutV1} from "./editor-release-source";\nimport {requireCurrentJackCanonicalCutV1,requireJackLockTreeCutV1} from "./jack-canonical-cut";');
replace('stages=["lv","lz","nr","md","mv"]','stages=["lv","lz",cancellationStage,releaseEditorSourcePins.stage,"mv"]');
replace('command==="--prepare-check"?"nt":"mb"','command==="--prepare-check"?"nt7":"mb7"');
replace('"jack-current-source-pins-v4.json"','"jack-current-source-pins-r2.json"');
replace('bf90dcfc847a9c1eeb81c8b3691422c2f8cd00385c3a3967deb204b1a2707b20',pin);
replace('["md",editorRun!]','[releaseEditorSourcePins.stage,editorRun!]');
replace('["nr",cancellationRun!]','[cancellationStage,cancellationRun!]');
replace('if(label==="md")','if(label===releaseEditorSourcePins.stage)');
replace('  const scoped=relative(process.cwd(),import.meta.dirname);\n  const recorded=(value:string)=>new TextDecoder().decode(Buffer.from(value).subarray(0,200),{stream:true});\n','');
replace('const expected="repo stage cargo "+join(scoped,"🗑️generated","md")+" --store=isolated -- test --locked --manifest-path 🧰️framework/Cargo.toml -p semio-framework-editor -p semio-framework-canvas --lib --jobs 1";\n   assert.equal(run.command,recorded(expected),label);','await requireCurrentEditorCutV1(process.cwd(),import.meta.dirname,id);');
replace(" for(const file of await fileList(lockedPreview)){\n  const path=relative(lockedPreview,file);\n  assert(original.has(path)||file.endsWith(\"/Cargo.lock\"),\"Unexpected lock owner output: \"+path);\n }"," const locked=await fileList(lockedPreview);\n const member=(tree:string,path:string)=>relative(tree,path).split(sep).join(\"/\");\n const deletions=(id:string)=>readFile(join(generated,id,\"stage.json\"),\"utf8\").then(text=>JSON.parse(text).deletes as string[]);\n requireJackLockTreeCutV1(\n  {writes:copied.map(path=>member(basePreview,path)),deletes:await deletions(\"lx\")},\n  changes,\n  {writes:locked.map(path=>member(lockedPreview,path)),deletes:await deletions(\"lz\")},\n );");
replace('import { requireCurrentLockRecovery } from "./current-lock-recovery";\n','');
replace(' await requireCurrentLockRecovery(process.cwd(),import.meta.dirname,lockRun!);',' const {changes}=await requireCurrentJackCanonicalCutV1(process.cwd(),import.meta.dirname,lockRun!);');
const start=text.indexOf('  if(label==="nr"){'),end=text.indexOf('\n  }\n }\n}',start);
assert(start>=0&&end>start);
text=text.slice(0,start)+'  if(label===cancellationStage)await requireCurrentCancellationCutV1(process.cwd(),import.meta.dirname,id,liveLocks);'+text.slice(end+4);
new Bun.Transpiler({loader:"ts"}).transformSync(text);
const [mode,...extra]=process.argv.slice(2);
assert((mode==="--write"||mode==="--verify")&&extra.length===0);
for(const [name,bytes] of [["jack-current-source-pins-r2.json",pinBytes],["compose-current-jack-r2.ts",text]] as const){
 const path=join(ticket,name);
 if(mode==="--write")writeFileSync(path,bytes);
 else assert.equal(readFileSync(path,"utf8"),bytes,path);
}
console.log(JSON.stringify({pins:pin,composer:sha(text)}));
