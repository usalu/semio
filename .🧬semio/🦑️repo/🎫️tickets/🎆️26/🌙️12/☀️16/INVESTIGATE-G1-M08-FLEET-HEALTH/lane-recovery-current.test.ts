import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

const base=resolve(import.meta.dir,"🗑️generated","lane-current"),live=join(base,"live"),lane=join(base,"lane");
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp",name=owner+"/📋️project.json";
const text=JSON.stringify({name:"repo-mcp",targets:{build:{dependsOn:[],options:{command:"repo ./📜️script.ts build",cwd:owner},executor:"repo:script"},install:{dependsOn:["build"],options:{command:"repo ./📜️script.ts install",cwd:owner},executor:"repo:script"}}});
for(const root of [live,lane]){const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);}
const sha=createHash("sha256").update(text).digest("hex"),state=globalThis as typeof globalThis & {laneFixture:unknown;laneFixtureImages:unknown};
state.laneFixture={version:1,root:live,sources:[{path:name,sha256:sha}]};
state.laneFixtureImages={version:1,images:[{path:name,byteLength:Buffer.byteLength(text),text}]};
Bun.plugin({name:"captured-source-fixture",setup(builder){builder.onLoad({filter:/🔏️revision\/🟨️\.mjs$/u,namespace:"file"},args=>({contents:readFileSync(args.path,"utf8").replace("import.meta.semioCapturedPhysicalSources","globalThis.laneFixture").replace("import.meta.semioCapturedPhysicalSourceImages","globalThis.laneFixtureImages"),loader:"js"}));}});
const receipt=join(base,"receipt.json");writeFileSync(receipt,JSON.stringify({mode:"root",liveRoot:live,snapshotRoot:lane}));
process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT=receipt;process.env.SEMIO_WORKSPACE_ROOT=lane;
const revision=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🟨️.mjs"));
const recovery=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts"));
writeFileSync(join(live,name),"changed after capture");
test("native recovery accepts the matching lane and reads the pinned owner",()=>{
 const plan=recovery.readNativeRepoRecoveryPlanV1(live,["run","repo-mcp:build","--configuration=release"]);expect(plan?.kind).toBe("frontend");
});
test("a changed lane owner is refused",()=>{
 const path=join(lane,name);writeFileSync(path,"changed in lane");
 expect(()=>recovery.readNativeRepoRecoveryPlanV1(live,["run","repo-mcp:build","--configuration=release"])).toThrow();writeFileSync(path,text);
});
test("unlisted captured and outside paths remain refused",()=>{
 expect(()=>revision.captureMatchingSourceRevisionV1(join(lane,"other"),join(live,"other"),1024,true)).toThrow();
 expect(()=>revision.captureBoundedSourceRevisionV1(join(base,"outside"),1024,true)).toThrow();
});
