import {strict as assert} from "node:assert";
import {mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {pathToFileURL,fileURLToPath} from "node:url";
import {applyPatch,createTwoFilesPatch,parsePatch} from "diff";
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/";
const reader=owner+"🩹️patch/🟦️.ts",stageOwner=owner+"🟦️.ts";
const patch=parsePatch(await Bun.file(new URL("./unicode-patch-stage.patch",import.meta.url)).text());
async function revised(path:string){const entry=patch.find(p=>p.newFileName==="b/"+path);assert.ok(entry);const s=applyPatch(await Bun.file(path).text(),entry,{fuzzFactor:0});assert.notEqual(s,false);return s as string}
const schema=await Bun.file(owner+"🩹️patch/🧬️schema/🔣️.json").json();
const sdkSchemaPath=resolve(dirname(reader),"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🧬️schema/🔣️.json");
const sdkSchema=await Bun.file(sdkSchemaPath).json();
const sdkPath=resolve(dirname(reader),"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts");
const sdk=await import(pathToFileURL(sdkPath).href);
const land=await import(pathToFileURL(resolve(dirname(reader),"../../🟦️.ts")).href),policy=land.readLandPolicyV1();
const live=await import(pathToFileURL(resolve(reader)).href);
const sha=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
function diff(path:string,before:string,after:string){const s=createTwoFilesPatch("a/"+path,"b/"+path,before,after,"","",{context:3});return s.replace(/^={3,}\n/u,`diff --git a/${path} b/${path}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n")}
async function moduleReader(inject=false){let s=await revised(reader);s=s.replace('import schema from "./🧬️schema/🔣️.json" with {type:"json"};',`const schema=${JSON.stringify(schema)};`);s=s.replace('import toolingSchema from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🧬️schema/🔣️.json" with {type:"json"};',`const toolingSchema=${JSON.stringify(sdkSchema)};`);if(inject){s=s.replace('import {applyToolingPatchImagesV1,assertToolingPatchV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts";',`import {assertToolingPatchV1} from ${JSON.stringify(pathToFileURL(sdkPath).href)};const applyToolingPatchImagesV1=()=>new Map([["intruder",new Uint8Array([0])]]);`)}s=s.replace(/from "(\.{1,2}\/[^"]+)"/g,(_m,p)=>`from ${JSON.stringify(pathToFileURL(resolve(dirname(reader),p)).href)}`);const js=new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(s);const url="data:text/javascript;base64,"+Buffer.from(js).toString("base64");return {mod:await import(url),url}}
const candidate=await moduleReader(),evil=await moduleReader(true);
let stageCode=await revised(stageOwner);stageCode=stageCode.replace('from "./🩹️patch/🟦️.ts"',`from ${JSON.stringify(candidate.url)}`).replace(/from "(\.{1,2}\/[^"]+)"/g,(_m,p)=>`from ${JSON.stringify(pathToFileURL(resolve(dirname(stageOwner),p)).href)}`);const stage=await import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(stageCode)).toString("base64"));
const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));await mkdir(generated,{recursive:true});const dir=await mkdtemp(join(generated,"u")),work=join(dir,"r"),staging=join(dir,"s");
try{
 let path="";for(let n=32;n>=1;n--){const trial="✏️s/"+"🧬".repeat(n)+"/"+"🧬".repeat(n)+"/f.txt";if(Buffer.byteLength(trial)>256&&join(work,trial).length<=256){path=trial;break;}}assert.ok(path,"Unicode path must fit local absolute UTF-16 while exceeding 256 UTF-8 bytes");
 await mkdir(join(work,dirname(path)),{recursive:true});await mkdir(staging);
 const before="alpha\ndiff --git a/fake b/fake\n--- a/fake\nend\n",after="alpha\ndiff --git a/fake b/fake\n--- a/fake\n+++ b/fake\nend\n",patchText=diff(path,before,after);assert.equal(applyPatch(before,patchText,{fuzzFactor:0}),after);
 await writeFile(join(work,path),before);await writeFile(join(staging,"a.patch"),patchText);
 const desc={version:1,lane:"unicode",patch:"a.patch",patchSha256:sha(patchText),files:[{path,pre:sha(before),post:sha(after)}]};
 const put=async(d:unknown,p=patchText)=>{await writeFile(join(staging,"a.patch"),p);await writeFile(join(staging,"patch-stage.json"),JSON.stringify(d));};
 await put(desc);
 assert.throws(()=>live.readPatchStageV1(work,staging,policy),/path ceiling/);
 assert.throws(()=>sdk.applyToolingPatchImagesV1(new Map([[path,Buffer.from(before)]]),patchText),/path ceiling/);
 const resolved=candidate.mod.readPatchStageV1(work,staging,policy);assert.equal(Buffer.from(resolved.changeset.bytes.get(path)).toString(),after);resolved.verify();assert.equal(await readFile(join(work,path),"utf8"),before);
 assert.throws(()=>evil.mod.readPatchStageV1(work,staging,policy),/alias output/);
 await writeFile(join(work,path),"changed\n");assert.throws(()=>resolved.verify());await writeFile(join(work,path),before);
 await put({...desc,files:[{...desc.files[0],post:sha("wrong")} ]});assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy));await put(desc);

 const malformed=[patchText.replace(" b/"+path," b/other"),patchText.replace("+++ b/"+path,"+++ b/other"),patchText.replace("--- a/"+path,"--- a/../escape")];
 for(const p of malformed){await put({...desc,patchSha256:sha(p)},p);assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy));}
 await put({...desc,files:[{...desc.files[0],path:"../outside"}]});assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy));
 await put({...desc,files:[{...desc.files[0],path:"✏️s/"+ "a".repeat(240)}]});assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy));
 const wrong=diff("✏️s/missing",before,after);await put({...desc,patchSha256:sha(wrong),files:[{...desc.files[0],path:"✏️s/missing"}]},wrong);assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy));
 const short="✏️s/a",shortPatch=diff(short,before,after);assert.equal(Buffer.from(sdk.applyToolingPatchImagesV1(new Map([[short,Buffer.from(before)]]),shortPatch).get(short)).toString(),after);
 assert.throws(()=>sdk.applyToolingPatchImagesV1(new Map(),"x".repeat(sdkSchema.definitions.Protocol.const.maximumBytes+1)),/byte ceiling/);
 await put(desc);
 let invoked=false;const request={root:work,directory:staging,files:[],language:"en",environment:{}},ports={policy,overlayBase:join(dir,"over"),rule:{...stage.STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},build:async()=>{invoked=true}};
 const over=stage.stageOverlayPathV1(ports.overlayBase,staging,desc.lane,ports.rule);assert.ok(join(over,path).length>policy.limits.maximumPathCharacters);
 await assert.rejects(()=>stage.withPatchOverlayV1(request,ports,()=>"overlay",async()=>{}));assert.equal(invoked,false);

 const shortPath="✏️s/a";await mkdir(join(work,"✏️s"),{recursive:true});await writeFile(join(work,shortPath),before);

 const noNewlineBefore="head\nlast",noNewlineAfter="head\nchanged",secondPatch=diff(shortPath,noNewlineBefore,noNewlineAfter);
 assert.equal(applyPatch(noNewlineBefore,secondPatch,{fuzzFactor:0}),noNewlineAfter);
 await writeFile(join(work,shortPath),noNewlineBefore);
 const multi=patchText+secondPatch,multiDesc={version:1,lane:"unicode",patch:"a.patch",patchSha256:sha(multi),files:[desc.files[0],{path:shortPath,pre:sha(noNewlineBefore),post:sha(noNewlineAfter)}]};
 await put(multiDesc,multi);const combined=candidate.mod.readPatchStageV1(work,staging,policy);assert.equal(Buffer.from(combined.changeset.bytes.get(path)).toString(),after);assert.equal(Buffer.from(combined.changeset.bytes.get(shortPath)).toString(),noNewlineAfter);combined.verify();
 const badHunk=patchText.replace(" alpha"," ALPHA");assert.notEqual(badHunk,patchText);await put({...desc,patchSha256:sha(badHunk)},badHunk);assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy));
 const traversal=diff("../outside",before,after);await put({...desc,patchSha256:sha(traversal),files:[{path:"../outside",pre:sha(before),post:sha(after)}]},traversal);assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy));
 await writeFile(join(work,shortPath),before);
 const pinned={version:1,lane:"unicode",patch:"a.patch",patchSha256:sha(shortPatch),files:[{path:shortPath,pre:sha(before),post:sha(after)}],inputs:[{path,sha256:sha(before)}]};
 await put(pinned,shortPatch);candidate.mod.readPatchStageV1(work,staging,policy).verify();
 assert.ok(join(over,shortPath).length<=policy.limits.maximumPathCharacters);invoked=false;
 await assert.rejects(()=>stage.withPatchOverlayV1(request,ports,()=>"overlay",async()=>{}));assert.equal(invoked,false);

 let symlinkChecked=true;
 try {
  await (await import("node:fs/promises")).symlink(join(work,"✏️s"),join(work,"✏️s/link"),"dir");
  const linkPath="✏️s/link/a",linkPatch=diff(linkPath,before,after);
  await put({...desc,patchSha256:sha(linkPatch),files:[{path:linkPath,pre:sha(before),post:sha(after)}]},linkPatch);
  assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy));
 } catch(error:any) {if(["EPERM","EACCES","ENOTSUP"].includes(error.code))symlinkChecked=false;else throw error}
 const repeated=shortPatch+shortPatch;await put({...desc,patchSha256:sha(repeated),files:[{path:shortPath,pre:sha(before),post:sha(after)}]},repeated);assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy));
 const many=Array.from({length:sdkSchema.definitions.Protocol.const.maximumFiles+1},(_,i)=>"✏️s/m"+i);
 const manyPatch=many.map(p=>diff(p,before,after)).join("");
 await put({...desc,patchSha256:sha(manyPatch),files:many.map(p=>({path:p,pre:sha(before),post:sha(after)}))},manyPatch);
 assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy));
 await put(desc);
 const fd=await (await import("node:fs/promises")).open(join(staging,"a.patch"),"w");await fd.truncate(sdkSchema.definitions.Protocol.const.maximumBytes+1);await fd.close();
 assert.throws(()=>candidate.mod.readPatchStageV1(work,staging,policy),/bounded regular file/);
 await put(desc);

 await rm(join(work,"✏️s/link"),{force:true});await rm(join(work,"✏️s",path.split("/")[1]),{recursive:true,force:true});
 const shortDesc={version:1,lane:"unicode",patch:"a.patch",patchSha256:sha(shortPatch),files:[{path:shortPath,pre:sha(before),post:sha(after)}]};
 await put(shortDesc,shortPatch);const positivePorts={...ports,build:async(_root:string,overPath:string)=>{await mkdir(overPath,{recursive:true})}};
 let rendered=false;await stage.withPatchOverlayV1(request,positivePorts,()=>"overlay",async(overPath:string)=>{rendered=true;assert.equal(await readFile(join(overPath,shortPath),"utf8"),after)});
 assert.equal(rendered,true);assert.equal(await readFile(join(work,shortPath),"utf8"),before);
 console.log(JSON.stringify({relativeUtf8:Buffer.byteLength(path),sourceUtf16:join(work,path).length,overlayUtf16:join(over,path).length,symlinkChecked,result:"PASS independent diff, actual reader overlay injection, SDK unchanged, overflow/traversal/header/unknown alias"}));
}finally{await rm(dir,{recursive:true,force:true})}
