import assert from "node:assert/strict";
import {readFile,lstat} from "node:fs/promises";
import {join,resolve} from "node:path";
import {parsePatch,applyPatch} from "diff";
import Parser from "web-tree-sitter";
const t=import.meta.dirname,g=join(t,"🗑️generated"),obj=join(g,"sheet-objects"),sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const pinned=async(path:string,pin:string)=>{const b=await readFile(path);assert.equal(sha(b),pin,path);return b;};
const selectedPin="9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69",resultPin="e210b365aebaadc6b6847a8481ca3f48100de69fbc3fd22aeb7019e2dc3c986d",implPin="d82ce471bd10abf371a9b67559310b86d9a20d43174a90da58da1dde594418f4";
const [selectedBytes,resultBytes,receiptBytes,dxfBytes,implBytes,testsBytes,implPatch,testPatch]=await Promise.all([
 pinned(join(g,"bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json"),selectedPin),
 pinned(join(g,"bim-unselected-lturn-native-e210b365aebaadc6b684.json"),resultPin),
 pinned(join(g,"bim-candidate-source-1625.json"),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01"),
 pinned(join(t,"bim-dxf-cargo-layer-review-1739.json"),"38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c"),
 pinned(join(g,"bim-ifc-lturn-patch","patch-stage.json"),"b6ee05518baf6a8ace0ee1455c408941da56c08023addddc32659a68098b11fe"),
 pinned(join(g,"bim-ifc-lturn-native-tests","patch-stage.json"),"72f39ed548cf8b25d3a7ac03f45e261133ac767b193fbfd087d3a5fda77c10ef"),
 pinned(join(g,"bim-ifc-lturn-patch","input.patch"),implPin),
 pinned(join(g,"bim-ifc-lturn-native-tests","input.patch"),"aef2c60ca05147f624a5d95c09381fc6a2026ce7009f4d5efc5711553c29c10b"),
]);
const selected=JSON.parse(selectedBytes.toString()),result=JSON.parse(resultBytes.toString()),source=JSON.parse(receiptBytes.toString()),dxf=JSON.parse(dxfBytes.toString()),impl=JSON.parse(implBytes.toString()),tests=JSON.parse(testsBytes.toString());
assert.equal(tests.requiresPatchSha256,implPin);assert.equal(impl.patchSha256,implPin);assert.equal(selected.changes.length,110);assert.equal(result.changes.length,114);
const before=new Map(selected.changes.map((r:any)=>[r.path,r])),after=new Map(result.changes.map((r:any)=>[r.path,r]));assert.equal(before.size,110);assert.equal(after.size,114);
const staged=new Map([...impl.files,...tests.files].map((r:any)=>[r.path,r]));assert.equal(staged.size,7);
for(const [path,row] of before as Map<string,any>){const next=after.get(path) as any;assert.ok(next);assert.equal(next.before,row.before);assert.equal(next.stage,row.stage);assert.equal(next.source,row.source);if(!staged.has(path))assert.deepEqual(next,row);}
const object=async(pin:string)=>{const file=join(obj,pin),stat=await lstat(file);assert.ok(stat.isFile()&&!stat.isSymbolicLink());return pinned(file,pin);};
for(const row of selected.changes)await object(row.after);
for(const row of result.changes)await object(row.after);
const extra=[...after.keys()].filter(path=>!before.has(path));assert.equal(extra.length,4);let creations=0,layered=0;
for(const row of result.changes){
 const sourcePath=join(source.root,row.path);let original:string|null;try{original=sha(await readFile(sourcePath));}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;original=null;}
 if(original!==row.before){
  const chain=dxf.changes.find((item:any)=>item.path===row.path);assert.ok(chain,"Missing predecessor for "+row.path);
  assert.equal(chain.before,original);assert.equal(chain.after,row.before);await object(chain.after);layered++;
 }
}
assert.equal(layered,1);
for(const [stage,bytes] of [[impl,implPatch],[tests,testPatch]] as const){
 const patches=parsePatch(bytes.toString());assert.equal(patches.length,stage.files.length);
 for(const [index,patch] of patches.entries()){
  const row=stage.files[index],current=after.get(row.path) as any,base=before.get(row.path) as any;
  assert.equal(current.after,row.post);assert.equal(patch.newFileName,"b/"+row.path);
  let input:string;
  if(row.pre===null){assert.equal(patch.oldFileName,"/dev/null");assert.ok(!base);assert.equal(current.before,null);input="";creations++;}
  else {assert.equal(patch.oldFileName,"a/"+row.path);input=(base?await object(base.after):await readFile(join(source.root,row.path))).toString();assert.equal(sha(input),row.pre);}
  const applied=applyPatch(input,patch,{fuzzFactor:0});assert.equal(typeof applied,"string");assert.equal(sha(applied as string),row.post);assert.equal((await object(row.post)).toString(),applied);
 }
}
assert.equal(creations,2);
const metre=tests.files[1],millimetre=tests.files[2];assert.equal(metre.post,"54c4aac05e8a68c047d7e6d200ebb02d3ba6eefe188363bb19ba8bf95ef06b9f");assert.equal(millimetre.post,"2de1ca2f6b4a688f99c7d959bd10a081f8b4f611bfa73b9df24ee1fc1b3350d8");
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules","tree-sitter-wasms","out","tree-sitter-rust.wasm")));
for(const row of result.changes.filter((r:any)=>staged.has(r.path)&&r.path.endsWith(".rs"))){const tree=parser.parse((await object(row.after)).toString());assert.ok(tree&&!tree.rootNode.hasError(),row.path);}
console.log(JSON.stringify({review:resultPin,baseReview:selectedPin,baselineRows:before.size,totalRows:after.size,verifiedObjectReads:224,stagedPaths:7,newFiles:creations,priorLayerPreimages:layered,selected:false}));
