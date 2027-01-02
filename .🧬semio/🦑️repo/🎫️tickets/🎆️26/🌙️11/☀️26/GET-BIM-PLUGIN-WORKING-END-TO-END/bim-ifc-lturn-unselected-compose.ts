import assert from "node:assert/strict";
import { readFile, lstat, mkdtemp, writeFile, link, rm } from "node:fs/promises";
import { dirname, join } from "node:path";
import { parsePatch, applyPatch } from "diff";
import Ajv from "ajv";

const ticket=import.meta.dirname,g=join(ticket,"🗑️generated"),objects=join(g,"sheet-objects"),sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const pins={selected:"9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69",ancestor:"c872240f5205b245eb30470bbdff8ad0d0fd01b49640ca29f931fdc9dcb463ec",source:"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01",dxf:"38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c",schema:"f213544f6eadbd4510e0708e50e6620a5b702cedf13118c5a8dc3e5481d9a536",implementation:"b6ee05518baf6a8ace0ee1455c408941da56c08023addddc32659a68098b11fe",implementationPatch:"d82ce471bd10abf371a9b67559310b86d9a20d43174a90da58da1dde594418f4",tests:"72f39ed548cf8b25d3a7ac03f45e261133ac767b193fbfd087d3a5fda77c10ef",testsPatch:"aef2c60ca05147f624a5d95c09381fc6a2026ce7009f4d5efc5711553c29c10b"};
const get=async(path:string,pin:string)=>{const bytes=await readFile(path);assert.equal(sha(bytes),pin,path);return bytes;};
const [selectedBytes,ancestorBytes,sourceBytes,dxfBytes,schemaBytes,implBytes,implPatch,testBytes,testPatch]=await Promise.all([
 get(join(g,"bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json"),pins.selected),
 get(join(g,"bim-release-review-r09-ifc-c872240f5205b245eb30.json"),pins.ancestor),
 get(join(g,"bim-candidate-source-1625.json"),pins.source),
 get(join(ticket,"bim-dxf-cargo-layer-review-1739.json"),pins.dxf),
 get(join(ticket,"bim-source-layer-review.schema.json"),pins.schema),
 get(join(g,"bim-ifc-lturn-patch","patch-stage.json"),pins.implementation),
 get(join(g,"bim-ifc-lturn-patch","input.patch"),pins.implementationPatch),
 get(join(g,"bim-ifc-lturn-native-tests","patch-stage.json"),pins.tests),
 get(join(g,"bim-ifc-lturn-native-tests","input.patch"),pins.testsPatch),
]);
const selected=JSON.parse(selectedBytes.toString()),ancestor=JSON.parse(ancestorBytes.toString()),source=JSON.parse(sourceBytes.toString()),dxf=JSON.parse(dxfBytes.toString()),impl=JSON.parse(implBytes.toString()),tests=JSON.parse(testBytes.toString());
const valid=new Ajv().compile(JSON.parse(schemaBytes.toString()));assert.ok(valid(selected),JSON.stringify(valid.errors));assert.ok(valid(ancestor),JSON.stringify(valid.errors));
type Row={stage:"guest"|"host";path:string;before:string|null;after:string;source?:"live"|"object"};
const baseRows=new Map<string,Row>(selected.changes.map((row:Row)=>[row.path,row])),oldRows=new Map<string,Row>(ancestor.changes.map((row:Row)=>[row.path,row]));
assert.equal(baseRows.size,110);assert.equal(oldRows.size,110);assert.equal(selected.changes.length,baseRows.size);assert.equal(ancestor.changes.length,oldRows.size);
const prefix="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/",testPrefix=prefix+"🚪️io/📥️import/🏗️ifc/🧪️tests/🔬️unit/";
const expectedImpl=[prefix+"🚪️io/📥️import/🏗️ifc/📖️reader/🦀️.rs",prefix+"🚪️io/📥️import/🏗️ifc/🪜️circulation/🦀️.rs",prefix+"🚪️io/📥️import/🏗️ifc/🏗️elements/🦀️.rs",prefix+"🚪️io/📤️export/🗒️notes/🦀️.rs"],expectedTests=[testPrefix+"🦀️.rs",testPrefix+"lturn-m.ifc",testPrefix+"lturn-mm.ifc"];
const selectionChanges=new Set([prefix+"✏️editor/🎮️commands/🖇️underlays/🪟️windows/🦀️.rs",prefix+"✏️editor/🖥️play-app/🦀️.rs"]);
let differences=0;
for(const [path,row] of baseRows) {
 const prior=oldRows.get(path);assert.ok(prior,"Selected ancestor path absent");
 assert.equal(row.before,prior.before,"Selected ancestor preimage differs");
 assert.equal(row.stage,prior.stage);assert.equal(row.source,prior.source);
 if(row.after!==prior.after){assert.ok(selectionChanges.has(path),"Unexpected ancestor change");differences++;}
}
assert.equal(differences,2);assert.ok([...selectionChanges].every(path=>!expectedImpl.includes(path)&&!expectedTests.includes(path)));
const exists=async(p:string)=>{try {await lstat(p);return true;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}};
const object=async(pin:string)=>{const p=join(objects,pin),stat=await lstat(p);assert.ok(stat.isFile()&&!stat.isSymbolicLink(),"Invalid custody object");return get(p,pin);};
const exceptional=prefix+"🧬️schema/💡️inferences/📄️sheet-layout/📋️tables/🦀️.rs",priorRow=dxf.changes.find((row:Row)=>row.path===exceptional);
assert.ok(priorRow&&priorRow.source==="object");let exceptions=0;
for(const row of selected.changes as Row[]) {
 assert.equal(row.source,"object");await object(row.after);
 const frozenPath=join(source.root,row.path),found=await exists(frozenPath),frozen=found?sha(await readFile(frozenPath)):null;
 if(frozen!==row.before) {
  assert.equal(row.path,exceptional,"Unexpected layered preimage");assert.equal(frozen,priorRow.before);assert.equal(priorRow.after,row.before);await object(priorRow.after);exceptions++;
 }
}
assert.equal(exceptions,1);
assert.equal(impl.baseReviewSha256,pins.ancestor);assert.equal(impl.patchSha256,sha(implPatch));
assert.equal(tests.baseReviewSha256,pins.ancestor);assert.equal(tests.requiresPatchSha256,impl.patchSha256);assert.equal(tests.patchSha256,sha(testPatch));
const rows=new Map<string,Row>(selected.changes.map((row:Row)=>[row.path,{...row}])),changed=new Map<string,Uint8Array>(),touched=new Set<string>();
for(const [stage,patch,expected] of [[impl,implPatch,expectedImpl],[tests,testPatch,expectedTests]] as const) {
 assert.equal(stage.schema,"semio.bim.source-patch-stage/v1");const sections=parsePatch(patch.toString());assert.deepEqual(stage.files.map((row:any)=>row.path),expected);assert.equal(sections.length,expected.length);
 for(const [index,section] of sections.entries()) {
  const row=stage.files[index],path=row.path as string,parent=rows.get(path);
  assert.ok(!touched.has(path)&&!selectionChanges.has(path)&&!path.includes("\\")&&!path.includes(":")&&path.split("/").every((part:string)=>part&&part!=="."&&part!==".."));
  assert.ok(Buffer.byteLength(join(source.root,path))<=256);assert.equal(section.newFileName,"b/"+path);
  let before:string;
  if(row.pre===null){assert.equal(section.oldFileName,"/dev/null");assert.ok(!parent&&!await exists(join(source.root,path)),"New path already exists");before="";}
  else {assert.equal(section.oldFileName,"a/"+path);before=(parent?await object(parent.after):await readFile(join(source.root,path))).toString();assert.equal(sha(before),row.pre,"Selected preimage changed: "+path);}
  const edited=applyPatch(before,section,{fuzzFactor:0});assert.equal(typeof edited,"string");const bytes=Buffer.from(edited as string);assert.equal(sha(bytes),row.post,path);
  rows.set(path,parent?{...parent,after:row.post,source:"object"}:{stage:"guest",path,before:row.pre,after:row.post,source:"object"});changed.set(path,bytes);touched.add(path);
 }
}
assert.equal(touched.size,7);assert.equal(rows.size,114);
assert.equal(sha(changed.get(expectedTests[1])!),"54c4aac05e8a68c047d7e6d200ebb02d3ba6eefe188363bb19ba8bf95ef06b9f");
assert.equal(sha(changed.get(expectedTests[2])!),"2de1ca2f6b4a688f99c7d959bd10a081f8b4f611bfa73b9df24ee1fc1b3350d8");
for(const [path,base] of baseRows){const current=rows.get(path)!;assert.equal(current.before,base.before);assert.equal(current.stage,base.stage);if(!touched.has(path))assert.deepEqual(current,base);}
const review={schema:selected.schema,changes:[...rows.values()]};assert.ok(valid(review),JSON.stringify(valid.errors));const output=Buffer.from(JSON.stringify(review,null,2)+"\n"),pin=sha(output);
const reviewPath=join(g,"bim-unselected-lturn-native-"+pin.slice(0,20)+".json");assert.ok(Buffer.byteLength(reviewPath)<=256);
async function publishNewBytes(path:string,bytes:Uint8Array) {
 assert.ok(Buffer.byteLength(path)<=256);
 const work=await mkdtemp(join(dirname(path),"u-"));
 try {const pending=join(work,"c");await writeFile(pending,bytes,{flag:"wx"});try {await link(pending,path);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;const stat=await lstat(path);assert.ok(stat.isFile()&&!stat.isSymbolicLink());assert.equal(sha(await readFile(path)),sha(bytes));}}
 finally {await rm(work,{recursive:true,force:true});}
}
for(const bytes of changed.values())await publishNewBytes(join(objects,sha(bytes)),bytes);
await publishNewBytes(reviewPath,output);
console.log(JSON.stringify({review:reviewPath,sha256:pin,base:pins.selected,ancestor:pins.ancestor,changes:review.changes.length,newFiles:2,verifiedBasePreimages:110,layeredPreimages:exceptions,selected:false}));
