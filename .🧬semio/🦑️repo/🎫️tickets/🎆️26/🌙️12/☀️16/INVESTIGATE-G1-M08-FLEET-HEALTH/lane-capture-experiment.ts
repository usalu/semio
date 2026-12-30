import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import vectors from "./lane-capture-vectors.json";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";

const base=resolve(import.meta.dir,"🗑️generated","lane-capture"),live=join(base,"live"),lane=join(base,"lane"),name="owner/project.json",text="{\"captured\":true}\n";
for(const root of [live,lane]){mkdirSync(join(root,"owner"),{recursive:true});writeFileSync(join(root,name),text);}
const sha=createHash("sha256").update(text).digest("hex");
const state=globalThis as typeof globalThis & {laneFixture:unknown;laneFixtureImages:unknown};
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📋️project.json",ownerText=readFileSync(owner,"utf8"),ownerSha=createHash("sha256").update(ownerText).digest("hex");
const sources=[{path:name,sha256:sha},{path:owner,sha256:ownerSha}].sort((a,b)=>Buffer.compare(Buffer.from(a.path),Buffer.from(b.path)));
state.laneFixture={version:1,root:live,sources};
state.laneFixtureImages={version:1,images:[{path:name,byteLength:Buffer.byteLength(text),text},{path:owner,byteLength:Buffer.byteLength(ownerText),text:ownerText}]};
Bun.plugin({name:"captured-source-fixture",setup(builder){builder.onLoad({filter:/🔏️revision\/🟨️\.mjs$/u,namespace:"file"},args=>({contents:readFileSync(args.path,"utf8").replace("import.meta.semioCapturedPhysicalSources","globalThis.laneFixture").replace("import.meta.semioCapturedPhysicalSourceImages","globalThis.laneFixtureImages"),loader:"js"}));}});
const revision=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🟨️.mjs"));
if(process.env.SEMIO_LANE_CANDIDATE==="1")Bun.plugin({name:"lane-candidate",setup(builder){builder.onLoad({filter:/🧲️lane-bound\/🟨️\.mjs$/u,namespace:"file"},args=>({contents:readFileSync(args.path,"utf8")+"\n"+readFileSync(join(import.meta.dir,"lane-candidate.mjs"),"utf8"),loader:"js"}));}});
const laneModule=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧲️lane-bound/🟨️.mjs"));
const receipt=join(base,"receipt.json");writeFileSync(receipt,JSON.stringify({mode:"root",liveRoot:live,snapshotRoot:lane}));
const env={SEMIO_SOURCE_SNAPSHOT_RECEIPT:receipt,SEMIO_WORKSPACE_ROOT:lane};
const admitted=laneModule.laneBoundPathV1(join(live,name),env);
writeFileSync(join(live,name),"changed after capture");
test("snapshot lane resolves the exact captured owner",()=>{
 expect(admitted).toBe(join(lane,name));
 const path=process.env.SEMIO_LANE_CANDIDATE==="1"?laneModule.admittedCapturedLanePathV1(admitted,revision.bindCapturedPhysicalSourceV1,env):admitted;
 expect(revision.captureBoundedSourceRevisionV1(path,1024,true).text).toBe(text);
});
test("an unrelated outside source remains refused",()=>{
 expect(()=>revision.captureBoundedSourceRevisionV1(join(base,"outside.json"),1024,true)).toThrow();
});

test("an unlisted lane path stays refused",()=>{
 const unknown=join(lane,"owner","other.json");
 const path=process.env.SEMIO_LANE_CANDIDATE==="1"?laneModule.admittedCapturedLanePathV1(unknown,revision.bindCapturedPhysicalSourceV1,env):unknown;
 expect(()=>revision.captureBoundedSourceRevisionV1(path,1024,true)).toThrow();
});

if(process.env.SEMIO_LANE_CANDIDATE==="1")Bun.plugin({name:"recovery-owner-candidate",setup(builder){builder.onLoad({filter:/🚀️bootstrap\/⌨️cli\/🟦️\.ts$/u,namespace:"file"},args=>{let src=readFileSync(args.path,"utf8");const a="{captureBoundedSourceRevisionV1,captureWorkspaceProjectRevisionV1}",b="{captureBoundedSourceRevisionV1,captureWorkspaceProjectRevisionV1,bindCapturedPhysicalSourceV1}",c="{laneBoundPathV1}",d="{laneBoundPathV1,admittedCapturedLanePathV1}",e="captureBoundedSourceRevisionV1(laneBoundPathV1(join(owner,\"📋️project.json\")),",f="captureBoundedSourceRevisionV1(admittedCapturedLanePathV1(laneBoundPathV1(join(owner,\"📋️project.json\")),bindCapturedPhysicalSourceV1),";for(const [before,after] of [[a,b],[c,d],[e,f]]){if(src.split(before).length!==2)throw Error("candidate source changed: "+before);src=src.replace(before,after);}return{contents:src,loader:"ts"};});}});
process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT=receipt;process.env.SEMIO_WORKSPACE_ROOT=lane;
const recovery=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts"));
test("native recovery reads its admitted owner image through the lane",()=>{
 const plan=recovery.readNativeRepoRecoveryPlanV1(live,["run","repo-mcp:build","--configuration=release"]);
 expect(plan?.kind).toBe("frontend");
});

test("a receipt for a different captured root cannot authorize the lane",()=>{
 const other=join(base,"other-receipt.json");writeFileSync(other,JSON.stringify({mode:"root",liveRoot:join(base,"other"),snapshotRoot:lane}));
 const otherEnv={SEMIO_SOURCE_SNAPSHOT_RECEIPT:other,SEMIO_WORKSPACE_ROOT:lane};
 const path=process.env.SEMIO_LANE_CANDIDATE==="1"?laneModule.admittedCapturedLanePathV1(admitted,revision.bindCapturedPhysicalSourceV1,otherEnv):admitted;
 expect(path).toBe(admitted);expect(()=>revision.captureBoundedSourceRevisionV1(path,1024,true)).toThrow();
});

test("lane mapping matches shared vectors and an independent schema validator",()=>{
 const other=join(base,"vector-other-receipt.json");writeFileSync(other,JSON.stringify({mode:"root",liveRoot:join(base,"other"),snapshotRoot:lane}));
 const ajv=new Ajv();
 for(const row of vectors.cases){
  const path=row.path==="captured"?admitted:row.path==="unlisted"?join(lane,"owner","other.json"):join(base,"outside.json");
  const settings=row.receipt==="valid"?env:{SEMIO_SOURCE_SNAPSHOT_RECEIPT:other,SEMIO_WORKSPACE_ROOT:lane};
  const actual=process.env.SEMIO_LANE_CANDIDATE==="1"?laneModule.admittedCapturedLanePathV1(path,revision.bindCapturedPhysicalSourceV1,settings):path;
  const expected=row.expected==="live"?join(live,name):path;
  expect(ajv.compile({type:"string",const:expected})(actual)).toBe(true);
 }
});

test("workspace and lane boundary mismatches do not create an alias",()=>{
 const outside=join(base,"lane-neighbor","owner","project.json");
 const wrongWorkspace={...env,SEMIO_WORKSPACE_ROOT:join(base,"other-workspace")};
 for(const [path,settings] of [[outside,env],[admitted,wrongWorkspace]] as const){
  const mapped=process.env.SEMIO_LANE_CANDIDATE==="1"?laneModule.admittedCapturedLanePathV1(path,revision.bindCapturedPhysicalSourceV1,settings):path;
  expect(mapped).toBe(path);expect(()=>revision.captureBoundedSourceRevisionV1(mapped,1024,true)).toThrow();
 }
});
