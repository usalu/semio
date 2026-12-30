import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {cp,lstat,mkdir,readFile,readdir,rm,writeFile} from "node:fs/promises";
import {isAbsolute,join,relative,sep} from "node:path";
import {readCompletedRepoRunV1} from "./repo-recorded-child";
import {releaseRunId} from "./release-run-cut";
import {stageRunTextV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/📖️texts/🟦️.ts";


const fixes=new Map([
 ["🧰️framework/🔨️modules/✍️editor/🔤️text-geometry/🦀️.rs",["bbb3113d894d47a0198deaf27a177584a9728fe2d97dc0736e0e690720edb75a","cbe4e1e308508d6fa8ece210be2a91067c52008cfc28a463f0cae906430c1ddf"]],
 ["🧰️framework/🔨️modules/🖼️canvas/🎬️scene/🏷️text/🦀️.rs",["a31be71b7d4468c4922807104d02c187189447d453c0430250d8a61054103529","65638dc57efc4ce4da54db289df7b06f5c2e86ef92572f18f3ed86c4d89b4eec"]],
] as const);
const pins={
 nt:["5427c5db1bf9233853f66c8202fe865b0be8cd012669c43e1d03e7f368a05589","eda7a5d9cb7f180c85076b693965ceffb2fa6af09b821d7f71a7c31727b4f85f",84],
 nz:["08d8721b7555d98b18dc6d58469291ae5ee115f2500379f00913c83229ced2d0","dc67e52f81bab1fc67cf2f76aeaa4c5afb4829f9e2ce5ed1ced6e9c6c0ee76f4",100],
} as const;
type Stage=keyof typeof pins;
export const releaseSourceStage={nt:"nt7",nz:"nz7"} as const;
const canvasText="🧰️framework/🔨️modules/🖼️canvas/🎬️scene/🏷️text/🦀️.rs";
export const releaseEditorSourcePins=Object.freeze({
 stage:"md3",
 manifest:"b1cdde58be0ff50e0eef2c305dc28166a81ce685a17273254b01029c597a9e81",
 canvas:"7b0fb48ffebf56b98414493366f0f6dd5ada1da8449043fa0e794c131a234eda",
});
const workerFixture="🧰️framework/🔨️modules/🧵️job/👷️worker/🎟️turn/🧪️tests/🦀️.rs";
const workerBefore="9427e6c0e5de2f230a4c42ef92ab73fb8f65e9749062629041c9d99df173b17e";
const workerAfter="c3bd2b0adf07ac9c57a765f4e91f64bef4a608c1efc38c56ddc21a944a1c2988";
const workerStagePin="05bd757a9a4bf5aea11728625a5291d53862125abbb092c6c843e85ebe3263e0";
const sha=(data:string|Uint8Array)=>createHash("sha256").update(data).digest("hex");

/** 🧰 Uses the same staged editor invocation for readiness, composition and delivery. */
export function currentEditorArgsV1(root:string,ticket:string){
 const scope=relative(root,ticket);
 assert(scope&&!scope.startsWith(".."));
 return ["stage","cargo",join(scope,"🗑️generated",releaseEditorSourcePins.stage),"--store=isolated","--","test","--locked","--manifest-path","🧰️framework/Cargo.toml","-p","semio-framework-editor","-p","semio-framework-canvas","--lib","--jobs","1"];
}

/** 🎯 Requires the unfiltered editor and Canvas library results from the managed Cargo transcript. */
export function requireEditorNativeTranscriptV1(log:string){
 const suites=new Set(["canvas","editor"]);
 const launch=/^\s*Running unittests .+ \(.+[\\/]semio_framework_(canvas|editor)-[0-9a-f]+(?:\.exe)?\)\s*$/u;
 const verdict=/^test result: ok\. ([1-9]\d*) passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in \d+(?:\.\d+)?s$/u;
 let active:string|undefined,count:string|undefined,picks=0;
 for(const line of log.split(/\r?\n/u)){
  if(line.trimStart().startsWith("Running unittests ")){
   const suite=launch.exec(line)?.[1];
   assert(!active&&suite&&suites.delete(suite),"Unexpected native editor test suite");
   active=suite;count=undefined;
  }else if(active){
   const running=/^running ([1-9]\d*) tests?$/u.exec(line)?.[1];
   if(running){assert(!count,"Duplicate native editor test count");count=running;}
   if(line==="test component::tests::pick_targets_reports_line_and_token ... ok"){
    assert.equal(active,"editor");picks++;
   }
   if(line.startsWith("test result: ")){
    assert(count&&verdict.exec(line)?.[1]===count,"Full native editor or Canvas library verdict required");
    active=undefined;
   }
  }
 }
 assert(!active&&suites.size===0&&picks===1,"Both successful libraries and the editor pointer test are required");
}

/** 🪪 Authenticates the exact stage invocation and its successful native test child. */
export async function requireCurrentEditorCutV1(root:string,ticket:string,id:string){
 const args=currentEditorArgsV1(root,ticket),recorded=await readCompletedRepoRunV1(root,id,args);
 const lines=recorded.log.split(/\r?\n/u),cargo=args.slice(args.indexOf("--")+1);
 const progress=stageRunTextV1("en","progress.cargo",{arguments:cargo.join(" "),store:"isolated",configuration:"prototype"});
 assert.equal(lines.filter(line=>line===progress).length,1,"Exact staged editor test arguments required");
 const overlays=new Set(lines.flatMap(line=>{
  const overlay=/^\[stage\] overlay (.+) \((?:built|refreshed)\)$/u.exec(line)?.[1];
  return overlay&&isAbsolute(overlay)?[overlay]:[];
 }));
 assert.equal(overlays.size,1,"Exactly one staged editor overlay required");
 const overlay=[...overlays][0]!,manifest=cargo.indexOf("--manifest-path")+1;
 cargo[manifest]=join(overlay,cargo[manifest]!);
 const childArgs=["tools","exec","--cwd",root,"cargo","--",...cargo];
 const command=new TextDecoder().decode(Buffer.from(["repo",...childArgs].join(" ")).subarray(0,200),{stream:true});
 const children=new Set(lines.flatMap(line=>{
  const child=/^Run (\S+): output and log are kept on this machine in /u.exec(line)?.[1];
  return child&&child!==id&&releaseRunId.test(child)?[child]:[];
 }));
 const completed=[];
 for(const child of children){
  const row=JSON.parse(await readFile(join(root,".cache","f","runs",child,"run.json"),"utf8"));
  if(row.command===command&&row.state==="finished"&&row.exitCode===0)completed.push(child);
 }
 assert.equal(completed.length,1,"Exactly one completed native editor Cargo child required");
 const proof=await readCompletedRepoRunV1(root,completed[0]!,childArgs);
 assert(proof.record.startedAtMs>=recorded.record.startedAtMs&&proof.record.finishedAtMs<=recorded.record.finishedAtMs);
 requireEditorNativeTranscriptV1(proof.log);
}

async function physical(path:string){const s=await lstat(path);assert(s.isFile()&&!s.isSymbolicLink(),path);return readFile(path)}
async function inventory(tree:string){
 const result:[string,string][]=[];
 for(const item of await readdir(tree,{recursive:true,withFileTypes:true})){
  if(item.isDirectory())continue;
  assert(item.isFile(),item.name);
  const file=join(item.parentPath,item.name);
  result.push([relative(tree,file).split(sep).join("/"),sha(await physical(file))]);
 }
 return result.sort(([a],[b])=>a<b?-1:a>b?1:0);
}

/** 🧰 Derives the complete corrected inventory from the pinned archive. */
async function plan(generated:string,stage:Stage){
 const prior=join(generated,stage),tree=join(prior,"tree"),manifest=await physical(join(prior,"stage.json"));
 const [manifestPin,inventoryPin,count]=pins[stage];
 assert.equal(sha(manifest),manifestPin);
 const meta=JSON.parse(manifest.toString("utf8")),rows=await inventory(tree);
 assert.equal(meta.id,stage);assert.equal(rows.length,count);assert.equal(sha(JSON.stringify(rows)),inventoryPin);
 const replacements=new Map<string,Buffer>(),invalid=String.raw`\u{1f9ea}\uFE0Ftests`;
 for(const [path,[before,after]] of fixes){
  const bytes=await physical(join(tree,path));
  assert.equal(sha(bytes),before);
  const source=bytes.toString("utf8");
  assert.equal(source.split(invalid).length,2);
  const fixed=Buffer.from(source.replace(invalid,"🧪️tests"));
  assert.equal(sha(fixed),after);replacements.set(path,fixed);
 }
 const editorStage=join(generated,releaseEditorSourcePins.stage);
 assert.equal(sha(await physical(join(editorStage,"stage.json"))),releaseEditorSourcePins.manifest);
 const canvas=await physical(join(editorStage,"tree",canvasText));
 assert.equal(sha(canvas),releaseEditorSourcePins.canvas);
 assert(canvas.toString("utf8").includes("../../🧪️tests/label-hit.json"));
 replacements.set(canvasText,canvas);
 const workerStage=join(generated,"nr5");
 assert.equal(sha(await physical(join(workerStage,"stage.json"))),workerStagePin);
 assert.equal(sha(await physical(join(tree,workerFixture))),workerBefore);
 const worker=await physical(join(workerStage,"tree",workerFixture));
 assert.equal(sha(worker),workerAfter);
 replacements.set(workerFixture,worker);
 const corrected=rows.map(([path,digest])=>[path,replacements.has(path)?sha(replacements.get(path)!):digest] as const);
 const id=releaseSourceStage[stage],next=JSON.stringify({...meta,id},null,2)+"\n";
 return {id,prior,replacements,corrected,next,manifestSha256:sha(next),inventorySha256:sha(JSON.stringify(corrected))};
}

/** 🔏 Proves the complete corrected tree, manifest, and shared base data. */
export async function verifyEditorReleaseSourceV1(generated:string,stage:Stage){
 const expected=await plan(generated,stage),target=join(generated,expected.id);
 assert.equal(sha(await physical(join(target,"stage.json"))),expected.manifestSha256);
 assert.deepEqual(await inventory(join(target,"tree")),expected.corrected);
 assert.deepEqual(await inventory(join(target,"base")),await inventory(join(expected.prior,"base")));
 return expected;
}

if(import.meta.main){
 const [mode,...extra]=process.argv.slice(2);
 assert((mode==="--write"||mode==="--verify")&&extra.length===0);
 const generated=join(import.meta.dirname,"🗑️generated");
 for(const stage of ["nt","nz"] as const){
  const expected=await plan(generated,stage),target=join(generated,expected.id);
  if(mode==="--write"){
   for(const [directory,rows] of [["tree",expected.corrected],["base",await inventory(join(expected.prior,"base"))]] as const)
    for(const [path] of rows)assert(join(target,directory,path).length<=256,path);
   await mkdir(target);
   try{
    for(const directory of ["tree","base"])await cp(join(expected.prior,directory),join(target,directory),{recursive:true,errorOnExist:true,force:false});
    for(const [path,bytes] of expected.replacements)await writeFile(join(target,"tree",path),bytes);
    await writeFile(join(target,"stage.json"),expected.next,{flag:"wx",mode:0o644});
    await verifyEditorReleaseSourceV1(generated,stage);
   }catch(error){await rm(target,{recursive:true,force:true});throw error}
  }else await verifyEditorReleaseSourceV1(generated,stage);
  console.log(JSON.stringify({id:expected.id,manifestSha256:expected.manifestSha256,inventorySha256:expected.inventorySha256}));
 }
}
