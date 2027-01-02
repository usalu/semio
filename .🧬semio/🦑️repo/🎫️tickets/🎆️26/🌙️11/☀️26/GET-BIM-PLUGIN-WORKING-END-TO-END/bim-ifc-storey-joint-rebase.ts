import assert from "node:assert/strict";
import {readFile,mkdir,writeFile,lstat} from "node:fs/promises";
import {join} from "node:path";
import {parsePatch,applyPatch,createTwoFilesPatch,diffLines} from "diff";
const t=import.meta.dirname,g=join(t,"🗑️generated"),o=join(g,"sheet-objects"),stage=join(g,"bim-ifc-storey-joint-rebase"),sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const get=async(path:string,pin:string)=>{const b=await readFile(path);assert.equal(sha(b),pin,path);return b;};
const [baseBytes,sourceBytes,implBytes,implPatch,testBytes,testPatch,ltImplBytes,ltImplPatch,ltTestBytes,ltTestPatch]=await Promise.all([
 get(join(g,"bim-unselected-lturn-native-e210b365aebaadc6b684.json"),"e210b365aebaadc6b6847a8481ca3f48100de69fbc3fd22aeb7019e2dc3c986d"),
 get(join(g,"bim-candidate-source-1625.json"),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01"),
 get(join(g,"bim-ifc-storey-placement-patch","patch-stage.json"),"ce6234aa25810ec23dece6979ea2676e470b2328baad75147e80737e58285ada"),
 get(join(g,"bim-ifc-storey-placement-patch","input.patch"),"e58b538236cf6ea93e2db1b3c20b41d18d24003a4b79fc16a353ee73ee5a36c5"),
 get(join(g,"bim-ifc-storey-placement-native-tests","patch-stage.json"),"1eaa1423fb08c565de85630b3dee77e5f36a86c0e16377901c803135b70c5d5e"),
 get(join(g,"bim-ifc-storey-placement-native-tests","input.patch"),"7255103251bf885d188dfc2b335e9470da52dd8cf9c0d72f9a786d5de4c9b993"),
 get(join(g,"bim-ifc-lturn-patch","patch-stage.json"),"b6ee05518baf6a8ace0ee1455c408941da56c08023addddc32659a68098b11fe"),
 get(join(g,"bim-ifc-lturn-patch","input.patch"),"d82ce471bd10abf371a9b67559310b86d9a20d43174a90da58da1dde594418f4"),
 get(join(g,"bim-ifc-lturn-native-tests","patch-stage.json"),"72f39ed548cf8b25d3a7ac03f45e261133ac767b193fbfd087d3a5fda77c10ef"),
 get(join(g,"bim-ifc-lturn-native-tests","input.patch"),"aef2c60ca05147f624a5d95c09381fc6a2026ce7009f4d5efc5711553c29c10b"),
]);
const base=JSON.parse(baseBytes.toString()),source=JSON.parse(sourceBytes.toString()),impl=JSON.parse(implBytes.toString()),tests=JSON.parse(testBytes.toString()),ltImpl=JSON.parse(ltImplBytes.toString()),ltTests=JSON.parse(ltTestBytes.toString());
assert.equal(impl.baseReviewSha256,"9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69");assert.equal(tests.baseReviewSha256,impl.baseReviewSha256);assert.equal(tests.requiresPatchSha256,impl.patchSha256);assert.equal(impl.patchSha256,sha(implPatch));assert.equal(tests.patchSha256,sha(testPatch));assert.equal(ltTests.requiresPatchSha256,ltImpl.patchSha256);
const selected=new Map(base.changes.map((row:any)=>[row.path,row])),ip=parsePatch(implPatch.toString()),tp=parsePatch(testPatch.toString()),lip=parsePatch(ltImplPatch.toString()),ltp=parsePatch(ltTestPatch.toString());assert.equal(ip.length,2);assert.equal(tp.length,4);assert.equal(lip.length,4);assert.equal(ltp.length,3);
const readObject=async(pin:string)=>{const p=join(o,pin),stat=await lstat(p);assert.ok(stat.isFile()&&!stat.isSymbolicLink());return (await get(p,pin)).toString();};
const apply=(s:string,p:any,pin:string)=>{const out=applyPatch(s,p,{fuzzFactor:0});assert.equal(typeof out,"string");assert.equal(sha(out as string),pin);return out as string;};
const spatial=impl.files[0],notes=impl.files[1],unit=tests.files[0],ltNotes=ltImpl.files[3],ltUnit=ltTests.files[0];
assert.equal(notes.path,ltNotes.path);assert.equal(notes.pre,ltNotes.pre);assert.equal(unit.path,ltUnit.path);assert.equal(unit.pre,ltUnit.pre);
const selectedSpatial=selected.get(spatial.path) as any;assert.equal(selectedSpatial.after,spatial.pre);const spatialBase=await readObject(spatial.pre),spatialAfter=apply(spatialBase,ip[0],spatial.post);
const notesBase=await readObject(notes.pre),lturnNotes=apply(notesBase,lip[3],ltNotes.post),storeyNotes=apply(notesBase,ip[1],notes.post);assert.equal((selected.get(notes.path) as any).after,ltNotes.post);
for(const value of [lturnNotes,storeyNotes])assert.ok(diffLines(notesBase,value).every(change=>!change.removed),"Expected notes-only insertions");
const notesMerged=applyPatch(lturnNotes,ip[1],{fuzzFactor:0}),reverse=applyPatch(storeyNotes,lip[3],{fuzzFactor:0});assert.equal(typeof notesMerged,"string");assert.equal(notesMerged,reverse,"Disjoint notes additions must commute");assert.ok(diffLines(notesBase,notesMerged as string).every(change=>!change.removed));
const unitBase=(await readFile(join(source.root,unit.path))).toString();assert.equal(sha(unitBase),unit.pre);const lturnUnit=apply(unitBase,ltp[0],ltUnit.post),storeyUnit=apply(unitBase,tp[0],unit.post);assert.equal((selected.get(unit.path) as any).after,ltUnit.post);assert.ok(lturnUnit.startsWith(unitBase)&&storeyUnit.startsWith(unitBase));
const unitMerged=unitBase+lturnUnit.slice(unitBase.length)+storeyUnit.slice(unitBase.length);assert.equal(unitMerged.split("fn lturn_real_metre_and_millimetre_fixtures_import_the_same_run()").length,2);assert.equal(unitMerged.split("fn storey_placement_real_metre_rotated_and_millimetre_fixtures()").length,2);
const inputs=[spatialBase,lturnNotes,lturnUnit],outputs=[spatialAfter,notesMerged as string,unitMerged],paths=[spatial.path,notes.path,unit.path];
for(let n=1;n<4;n++){const row=tests.files[n],section=tp[n];assert.equal(row.pre,null);assert.equal(section.oldFileName,"/dev/null");assert.ok(!selected.has(row.path));try{await lstat(join(source.root,row.path));throw Error("Fixture exists");}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}const output=apply("",section,row.post);assert.equal(output,await readFile(join(t,["","ifc-storey-placement-no-elevation.ifc","ifc-storey-placement-rotated.ifc","ifc-storey-placement-rotated-mm.ifc"][n]),"utf8"));inputs.push("");outputs.push(output);paths.push(row.path);}
for(const row of ltTests.files.slice(1))assert.equal(sha(await readObject(row.post)),row.post);
const patch=paths.map((path,n)=>createTwoFilesPatch(n<3?"a/"+path:"/dev/null","b/"+path,inputs[n],outputs[n],"","")).join("");
const sections=parsePatch(patch);assert.equal(sections.length,6);for(let n=0;n<6;n++)assert.equal(apply(inputs[n],sections[n],sha(outputs[n])),outputs[n]);
const descriptor={schema:"semio.bim.source-patch-stage/v1",baseReviewSha256:sha(baseBytes),patchSha256:sha(patch),files:paths.map((path,n)=>({path,pre:n<3?sha(inputs[n]):null,post:sha(outputs[n])}))};
await mkdir(stage);await writeFile(join(stage,"input.patch"),patch,{flag:"wx"});const data=JSON.stringify(descriptor,null,2)+"\n";await writeFile(join(stage,"patch-stage.json"),data,{flag:"wx"});
console.log(JSON.stringify({descriptorSha256:sha(data),...descriptor,notesCommutative:true,unitAppendExact:true}));
