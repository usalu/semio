import assert from "node:assert/strict";
import {readFile,lstat} from "node:fs/promises";
import {join,resolve} from "node:path";
import {parsePatch,applyPatch} from "diff";
import Ajv from "ajv";
import Ajv2020 from "ajv/dist/2020";
import Parser from "web-tree-sitter";
const t=import.meta.dirname,g=join(t,"🗑️generated"),o=join(g,"sheet-objects"),sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const get=async(path:string,pin:string)=>{const b=await readFile(path);assert.equal(sha(b),pin,path);return b;};
const [outBytes,baseBytes,selectedBytes,sourceBytes,dxfBytes,rebaseBytes,rebasePatch,prodBytes,prodPatch,testBytes,testPatch,ltProdBytes,ltProdPatch,ltTestBytes,ltTestPatch,reviewSchema,storeySchema,storeyVectors,rectSchema,rectVectors]=await Promise.all([
 get(join(g,"bim-unselected-lturn-storey-a40ad4caaac7f3a36cb4.json"),"a40ad4caaac7f3a36cb4c3fec855811c0e4cb60b9deead08b1affd193c322f09"),
 get(join(g,"bim-unselected-lturn-native-e210b365aebaadc6b684.json"),"e210b365aebaadc6b6847a8481ca3f48100de69fbc3fd22aeb7019e2dc3c986d"),
 get(join(g,"bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json"),"9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69"),
 get(join(g,"bim-candidate-source-1625.json"),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01"),
 get(join(t,"bim-dxf-cargo-layer-review-1739.json"),"38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c"),
 get(join(g,"bim-ifc-storey-joint-rebase","patch-stage.json"),"855a12502221f228c0fde6bdb4a104d414ab8691eb67b3fed9f7a7ff4b0bf365"),
 get(join(g,"bim-ifc-storey-joint-rebase","input.patch"),"227df8c14797ea36ac4194936da15570afb569f7f295536a91237d98786c6def"),
 get(join(g,"bim-ifc-storey-placement-patch","patch-stage.json"),"ce6234aa25810ec23dece6979ea2676e470b2328baad75147e80737e58285ada"),
 get(join(g,"bim-ifc-storey-placement-patch","input.patch"),"e58b538236cf6ea93e2db1b3c20b41d18d24003a4b79fc16a353ee73ee5a36c5"),
 get(join(g,"bim-ifc-storey-placement-native-tests","patch-stage.json"),"1eaa1423fb08c565de85630b3dee77e5f36a86c0e16377901c803135b70c5d5e"),
 get(join(g,"bim-ifc-storey-placement-native-tests","input.patch"),"7255103251bf885d188dfc2b335e9470da52dd8cf9c0d72f9a786d5de4c9b993"),
 get(join(g,"bim-ifc-lturn-patch","patch-stage.json"),"b6ee05518baf6a8ace0ee1455c408941da56c08023addddc32659a68098b11fe"),
 get(join(g,"bim-ifc-lturn-patch","input.patch"),"d82ce471bd10abf371a9b67559310b86d9a20d43174a90da58da1dde594418f4"),
 get(join(g,"bim-ifc-lturn-native-tests","patch-stage.json"),"72f39ed548cf8b25d3a7ac03f45e261133ac767b193fbfd087d3a5fda77c10ef"),
 get(join(g,"bim-ifc-lturn-native-tests","input.patch"),"aef2c60ca05147f624a5d95c09381fc6a2026ce7009f4d5efc5711553c29c10b"),
 get(join(t,"bim-source-layer-review.schema.json"),"f213544f6eadbd4510e0708e50e6620a5b702cedf13118c5a8dc3e5481d9a536"),
 get(join(t,"bim-ifc-storey-placement.schema.json"),"2196c6c4b53b5a8b30077082cf868da8babe45d61e6af17d2cb131f497b2dea0"),
 get(join(t,"bim-ifc-storey-placement.vectors.json"),"232294202373724f61cdc373a3125fb7109ac2f3b260c065dc91dc90a646ca5f"),
 get(join(t,"bim-ifc-rectangular-body.schema.json"),"0bb79793b90ae531e89f2a4f26aea831321585618f17b0204734992700dc7168"),
 get(join(t,"bim-ifc-rectangular-body.vectors.json"),"9f19f5445f565cf87f6cba0e17f2b14e6c07c412c30387e1cf289df383de3714"),
]);
const [out,base,selected,source,dxf,rebase,prod,tests,ltProd,ltTests]=[outBytes,baseBytes,selectedBytes,sourceBytes,dxfBytes,rebaseBytes,prodBytes,testBytes,ltProdBytes,ltTestBytes].map(b=>JSON.parse(b.toString()));
const validate=new Ajv().compile(JSON.parse(reviewSchema.toString()));for(const value of [out,base,selected])assert.ok(validate(value),JSON.stringify(validate.errors));
assert.ok(new Ajv({allowUnionTypes:true}).compile(JSON.parse(storeySchema.toString()))(JSON.parse(storeyVectors.toString())));
assert.ok(new Ajv2020().compile(JSON.parse(rectSchema.toString()))(JSON.parse(rectVectors.toString())));
assert.equal(tests.requiresPatchSha256,prod.patchSha256);assert.equal(ltTests.requiresPatchSha256,ltProd.patchSha256);assert.equal(rebase.baseReviewSha256,sha(baseBytes));assert.equal(rebase.patchSha256,sha(rebasePatch));
const map=(v:any)=>new Map(v.changes.map((r:any)=>[r.path,r]));const before=map(base),after=map(out),chosen=map(selected);assert.equal(before.size,114);assert.equal(after.size,117);assert.equal(chosen.size,110);
const changed=new Map(rebase.files.map((r:any)=>[r.path,r]));assert.equal(changed.size,6);
for(const [path,row] of before as Map<string,any>){const next=after.get(path) as any;assert.ok(next);assert.equal(next.before,row.before);assert.equal(next.stage,row.stage);assert.equal(next.source,row.source);if(!changed.has(path))assert.deepEqual(next,row);}
for(const [path,row] of chosen as Map<string,any>){const next=after.get(path) as any;assert.ok(next);assert.equal(next.before,row.before);assert.equal(next.stage,row.stage);assert.equal(next.source,row.source);}
const object=async(pin:string)=>{const p=join(o,pin),stat=await lstat(p);assert.ok(stat.isFile()&&!stat.isSymbolicLink());return get(p,pin);};
for(const review of [selected,base,out])for(const row of review.changes)await object(row.after);
let layered=0;for(const row of out.changes){const p=join(source.root,row.path);let original:string|null;try{original=sha(await readFile(p));}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;original=null;}if(original!==row.before){const prior=dxf.changes.find((item:any)=>item.path===row.path);assert.ok(prior,"Missing authorized parent for "+row.path);assert.equal(prior.before,original);assert.equal(prior.after,row.before);await object(prior.after);layered++;}}
assert.equal(layered,1);
const patch=parsePatch(rebasePatch.toString());assert.equal(patch.length,6);let created=0;
for(const [n,part] of patch.entries()){
 const row=rebase.files[n],parent=before.get(row.path) as any,current=after.get(row.path) as any;assert.equal(current.after,row.post);assert.equal(part.newFileName,"b/"+row.path);let pre:string;
 if(row.pre===null){assert.equal(part.oldFileName,"/dev/null");assert.ok(!parent);assert.equal(current.before,null);pre="";created++;}
 else {assert.equal(part.oldFileName,"a/"+row.path);assert.ok(parent);pre=(await object(parent.after)).toString();assert.equal(sha(pre),row.pre);}
 const v=applyPatch(pre,part,{fuzzFactor:0});assert.equal(typeof v,"string");assert.equal(sha(v as string),row.post);assert.equal((await object(row.post)).toString(),v);
}
assert.equal(created,3);
const doPatch=(text:string,part:any,pin:string)=>{const v=applyPatch(text,part,{fuzzFactor:0});assert.equal(typeof v,"string");assert.equal(sha(v as string),pin);return v as string;};
const ltP=parsePatch(ltProdPatch.toString()),sP=parsePatch(prodPatch.toString()),ltT=parsePatch(ltTestPatch.toString()),sT=parsePatch(testPatch.toString());
const n0=(await object(prod.files[1].pre)).toString(),a=doPatch(n0,ltP[3],ltProd.files[3].post),b=doPatch(n0,sP[1],prod.files[1].post),ab=applyPatch(a,sP[1],{fuzzFactor:0}),ba=applyPatch(b,ltP[3],{fuzzFactor:0});assert.equal(typeof ab,"string");assert.equal(ab,ba);assert.equal(sha(ab as string),rebase.files[1].post);
const u0=(await readFile(join(source.root,tests.files[0].path))).toString();assert.equal(sha(u0),tests.files[0].pre);const ua=doPatch(u0,ltT[0],ltTests.files[0].post),ub=doPatch(u0,sT[0],tests.files[0].post);assert.ok(ua.startsWith(u0)&&ub.startsWith(u0));assert.equal(sha(u0+ua.slice(u0.length)+ub.slice(u0.length)),rebase.files[2].post);
const fixturePins=["54c4aac05e8a68c047d7e6d200ebb02d3ba6eefe188363bb19ba8bf95ef06b9f","2de1ca2f6b4a688f99c7d959bd10a081f8b4f611bfa73b9df24ee1fc1b3350d8","5f876d53705c4abb710612867a59e321c02a4b49c115b6a4287097599d25be6b","798538c5dfcf992e12b80fa0d645ecdf39eb3dd7436328da3c462aa6adec6a84","568a75fe7ed5ac79ea89e7296d6a611bf0a5d7364f28a12951c1a2bff2b7cd95"];for(const pin of fixturePins){assert.ok(out.changes.some((row:any)=>row.after===pin&&row.before===null));await object(pin);}
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules","tree-sitter-wasms","out","tree-sitter-rust.wasm")));
for(const row of rebase.files.filter((row:any)=>row.path.endsWith(".rs"))){const tree=parser.parse((await object(row.post)).toString());assert.ok(tree&&!tree.rootNode.hasError(),row.path);}
console.log(JSON.stringify({review:sha(outBytes),parent:sha(baseBytes),selectedReview:sha(selectedBytes),selectedRows:chosen.size,parentRows:before.size,totalRows:after.size,priorLayerPreimages:layered,newFixtures:created,totalFixtureObjects:fixturePins.length,notesCommutative:true,unitAppendExact:true,selected:false}));
