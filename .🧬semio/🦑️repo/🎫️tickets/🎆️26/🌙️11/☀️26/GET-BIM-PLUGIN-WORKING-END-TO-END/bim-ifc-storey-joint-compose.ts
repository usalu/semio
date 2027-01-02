import assert from "node:assert/strict";
import {readFile,lstat,mkdtemp,writeFile,link,rm} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {parsePatch,applyPatch,diffLines} from "diff";
import Ajv from "ajv";
import Parser from "web-tree-sitter";
const t=import.meta.dirname,g=join(t,"🗑️generated"),o=join(g,"sheet-objects"),sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const get=async(path:string,pin:string)=>{const b=await readFile(path);assert.equal(sha(b),pin,path);return b;};
const [baseBytes,selectedBytes,sourceBytes,dxfBytes,rebaseBytes,rebasePatch,prodBytes,prodPatch,testBytes,testPatch,ltProdBytes,ltProdPatch,ltTestBytes,ltTestPatch,schemaBytes,vectorSchemaBytes,vectorBytes]=await Promise.all([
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
]);
const base=JSON.parse(baseBytes.toString()),selected=JSON.parse(selectedBytes.toString()),source=JSON.parse(sourceBytes.toString()),dxf=JSON.parse(dxfBytes.toString()),rebase=JSON.parse(rebaseBytes.toString()),prod=JSON.parse(prodBytes.toString()),tests=JSON.parse(testBytes.toString()),ltProd=JSON.parse(ltProdBytes.toString()),ltTests=JSON.parse(ltTestBytes.toString());
const valid=new Ajv().compile(JSON.parse(schemaBytes.toString()));assert.ok(valid(base),JSON.stringify(valid.errors));assert.ok(valid(selected),JSON.stringify(valid.errors));
assert.ok(new Ajv({allowUnionTypes:true}).compile(JSON.parse(vectorSchemaBytes.toString()))(JSON.parse(vectorBytes.toString())));
assert.equal(rebase.baseReviewSha256,sha(baseBytes));assert.equal(rebase.patchSha256,sha(rebasePatch));
assert.equal(prod.baseReviewSha256,sha(selectedBytes));assert.equal(tests.baseReviewSha256,sha(selectedBytes));assert.equal(tests.requiresPatchSha256,prod.patchSha256);assert.equal(ltTests.requiresPatchSha256,ltProd.patchSha256);
type Row={stage:"guest"|"host";path:string;before:string|null;after:string;source?:"live"|"object"};
const rows=new Map<string,Row>(base.changes.map((r:Row)=>[r.path,{...r}])),selectedRows=new Map<string,Row>(selected.changes.map((r:Row)=>[r.path,r]));assert.equal(rows.size,114);assert.equal(selectedRows.size,110);
const object=async(pin:string)=>{const p=join(o,pin),stat=await lstat(p);assert.ok(stat.isFile()&&!stat.isSymbolicLink());return get(p,pin);};
const exists=async(p:string)=>{try {await lstat(p);return true;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}};
const exceptional="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📄️sheet-layout/📋️tables/🦀️.rs",prior=dxf.changes.find((row:Row)=>row.path===exceptional);assert.ok(prior);let layered=0;
for(const row of base.changes as Row[]){
 assert.equal(row.source,"object");await object(row.after);const priorSelected=selectedRows.get(row.path);if(priorSelected){assert.equal(row.before,priorSelected.before);assert.equal(row.stage,priorSelected.stage);}
 const p=join(source.root,row.path),found=await exists(p),frozen=found?sha(await readFile(p)):null;
 if(frozen!==row.before){assert.equal(row.path,exceptional);assert.equal(frozen,prior.before);assert.equal(prior.after,row.before);await object(prior.after);layered++;}
}
assert.equal(layered,1);
for(const row of ltTests.files.slice(1))assert.equal(sha(await object(row.post)),row.post);
const apply=(s:string,p:any,pin:string)=>{const v=applyPatch(s,p,{fuzzFactor:0});assert.equal(typeof v,"string");assert.equal(sha(v as string),pin);return v as string;};
const lp=parsePatch(ltProdPatch.toString()),sp=parsePatch(prodPatch.toString()),ltp=parsePatch(ltTestPatch.toString()),stp=parsePatch(testPatch.toString()),rp=parsePatch(rebasePatch.toString());
assert.equal(rp.length,6);assert.equal(rebase.files.length,6);
const notes0=(await object(prod.files[1].pre)).toString(),ln=apply(notes0,lp[3],ltProd.files[3].post),sn=apply(notes0,sp[1],prod.files[1].post),merged=applyPatch(ln,sp[1],{fuzzFactor:0}),reverse=applyPatch(sn,lp[3],{fuzzFactor:0});assert.equal(typeof merged,"string");assert.equal(merged,reverse);assert.ok([ln,sn,merged as string].every(text=>diffLines(notes0,text).every(change=>!change.removed)));
const unit0=(await readFile(join(source.root,tests.files[0].path))).toString();assert.equal(sha(unit0),tests.files[0].pre);const lu=apply(unit0,ltp[0],ltTests.files[0].post),su=apply(unit0,stp[0],tests.files[0].post);assert.ok(lu.startsWith(unit0)&&su.startsWith(unit0));const unitMerged=unit0+lu.slice(unit0.length)+su.slice(unit0.length);
assert.equal(sha(merged as string),rebase.files[1].post);assert.equal(sha(unitMerged),rebase.files[2].post);
const changed=new Map<string,Uint8Array>(),seen=new Set<string>();
for(const [n,section] of rp.entries()){
 const row=rebase.files[n],path=row.path as string,parent=rows.get(path);assert.ok(!seen.has(path)&&!path.includes("\\")&&!path.includes(":")&&path.split("/").every((part:string)=>part&&part!=="."&&part!==".."));assert.ok(Buffer.byteLength(join(source.root,path))<=256);assert.equal(section.newFileName,"b/"+path);
 let input:string;
 if(row.pre===null){assert.equal(section.oldFileName,"/dev/null");assert.ok(!parent&&!await exists(join(source.root,path)));input="";}
 else{assert.equal(section.oldFileName,"a/"+path);assert.ok(parent);input=(await object(parent!.after)).toString();assert.equal(sha(input),row.pre);}
 const output=apply(input,section,row.post),bytes=Buffer.from(output);
 if(n===0){const original=apply((await object(prod.files[0].pre)).toString(),sp[0],prod.files[0].post);assert.equal(output,original);}
 if(n===1)assert.equal(output,merged);if(n===2)assert.equal(output,unitMerged);
 if(n>=3){const sourceFixture=["","ifc-storey-placement-no-elevation.ifc","ifc-storey-placement-rotated.ifc","ifc-storey-placement-rotated-mm.ifc"][n-2];assert.equal(output,await readFile(join(t,sourceFixture),"utf8"));assert.equal(row.post,tests.files[n-2].post);}
 rows.set(path,parent?{...parent,after:row.post,source:"object"}:{stage:"guest",path,before:null,after:row.post,source:"object"});changed.set(path,bytes);seen.add(path);
}
assert.equal(seen.size,6);assert.equal(rows.size,117);
for(const [path,row] of selectedRows){const current=rows.get(path)!;assert.equal(current.before,row.before);assert.equal(current.stage,row.stage);}
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules","tree-sitter-wasms","out","tree-sitter-rust.wasm")));
for(const [path,bytes] of changed)if(path.endsWith(".rs")){const tree=parser.parse(bytes.toString());assert.ok(tree&&!tree.rootNode.hasError(),path);if(path.endsWith("🧪️tests/🔬️unit/🦀️.rs")){const names=tree.rootNode.namedChildren.filter(n=>n.type==="function_item").map(n=>n.childForFieldName("name")?.text).filter(Boolean);assert.equal(new Set(names).size,names.length,"Duplicate unit test function");}}
const review={schema:base.schema,changes:[...rows.values()]};assert.ok(valid(review),JSON.stringify(valid.errors));const output=Buffer.from(JSON.stringify(review,null,2)+"\n"),pin=sha(output),reviewPath=join(g,"bim-unselected-lturn-storey-"+pin.slice(0,20)+".json");assert.ok(Buffer.byteLength(reviewPath)<=256);
async function publishNewBytes(path:string,bytes:Uint8Array){assert.ok(Buffer.byteLength(path)<=256);const temp=await mkdtemp(join(dirname(path),"u-"));try{const file=join(temp,"c");await writeFile(file,bytes,{flag:"wx"});try{await link(file,path);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;const stat=await lstat(path);assert.ok(stat.isFile()&&!stat.isSymbolicLink());assert.equal(sha(await readFile(path)),sha(bytes));}}finally{await rm(temp,{recursive:true,force:true});}}
for(const bytes of changed.values())await publishNewBytes(join(o,sha(bytes)),bytes);
await publishNewBytes(reviewPath,output);
console.log(JSON.stringify({review:reviewPath,sha256:pin,base:sha(baseBytes),selectedReview:sha(selectedBytes),changes:rows.size,newFiles:3,notesCommutative:true,unitAppendExact:true,verifiedBaselinePreimages:base.changes.length,layeredPreimages:layered,selected:false}));
