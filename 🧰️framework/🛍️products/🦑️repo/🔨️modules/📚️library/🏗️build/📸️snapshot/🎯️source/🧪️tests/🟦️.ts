import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync,lstatSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import projectSchema from "../../../🧬️schema/📋️project/🔣️.json" with {type:"json"};
import texts from "../../📖️texts/🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotDoorRequestV1,snapshotDoorV1} from "../../🚪️door/🟦️.ts";
import {snapshotRunV1} from "../../🟦️.ts";
import type {SnapshotPolicyV1} from "../../🪨️lane-store/🟦️.ts";
import {storeReceiptOutputV1} from "../../../🧾️store-receipt/🟨️.mjs";
import {snapshotReuseKeyV1} from "../../🔁️reuse/🟦️.ts";
import {snapshotGeneratedTargetV1,snapshotPublishOutputsV1,snapshotSourceLaneV1,snapshotSourceLimitsV1,snapshotSourcePlanV1,takeSnapshotSourceOptionV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const checkout=join(import.meta.dir,"../../../../../../../../..");
const oracle=JSON.parse((()=>{const result=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"../🧬️generated/🔣️.json")],{encoding:"utf8"});if(result.status!==0)throw Error(result.stderr||"Source oracle failed");return result.stdout;})()) as {options:readonly ({refused:true}|{remaining:string[];choice:string|null;pin:string|null})[];keys:readonly string[];outputs:readonly (string[]|null)[];generated:readonly (string[]|null)[];hashes:Record<string,string>};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-source-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(root:string,files:Record<string,string>)=>{for(const [path,body] of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),body);}};
const listing=(root:string,path="",found:Record<string,string>={}):Record<string,string>=>{for(const name of readdirSync(join(root,path))){const next=path===""?name:path+"/"+name;if(lstatSync(join(root,next)).isDirectory())listing(root,next,found);else found[next]=readFileSync(join(root,next),"utf8");}return found;};
const fragment=(key:keyof typeof texts.messages,language:"en"|"de")=>texts.messages[key][language].split("{")[0]!.trim();

test("the --source option is taken out of the arguments exactly as an independent argparse parser reads it",()=>{
 fixture.options.forEach((row,index)=>{
  const other=oracle.options[index]!;
  if("refused" in row){
   expect("refused" in other).toBe(true);
   const key=(row as {fragment?:"pin.invalid"}).fragment??"source.invalid";
   expect(()=>takeSnapshotSourceOptionV1(row.argv,{})).toThrow(fragment(key,"en"));expect(()=>takeSnapshotSourceOptionV1(row.argv,{})).toThrow(fragment(key,"de"));
   return;
  }
  const mine=takeSnapshotSourceOptionV1(row.argv,{});
  expect([...mine.argv]).toEqual(row.remaining);expect(mine.choice??null).toBe(row.choice as NonNullable<typeof mine.choice>|null);expect(mine.pin??null).toBe(row.pin);
  expect(other).toEqual({remaining:row.remaining,choice:row.choice,pin:row.pin});
 });
 expect(()=>takeSnapshotSourceOptionV1(["run","a:b","--source=x"],{SEMIO_LANGUAGE:"de"})).toThrow(fragment("source.invalid","de"));
 expect(()=>takeSnapshotSourceOptionV1(["run","a:b","--source=x"],{SEMIO_LANGUAGE:"de"})).not.toThrow(fragment("source.invalid","en"));
});

test("executionSource declarations hold under the project schema exactly as under Ajv, and the Play release tasks declare the snapshot",()=>{
 const ajv=new Ajv({strict:false,allErrors:true});const ajvValid=ajv.compile({$ref:"#/$defs/ExecutionSource",$defs:{ExecutionSource:projectSchema.$defs.ExecutionSource}});
 for(const row of fixture.declarations){
  const mine=validateJsonSchemaSubset({$defs:projectSchema.$defs,$ref:"#/$defs/ExecutionSource"} as never,row.value).length===0;
  expect(ajvValid(row.value)).toBe(row.valid);expect(mine).toBe(row.valid);
 }
 const play=JSON.parse(readFileSync(join(checkout,"🏢️semio-tech/🎡️play/📋️project.json"),"utf8")) as {targets:Record<string,{metadata?:{semio?:{executionSource?:unknown}}}>};
 for(const name of ["build","release-verify","release-export","test-release"]){
  const declared=play.targets[name]!.metadata!.semio!.executionSource;
  expect(ajvValid(declared)).toBe(true);expect((declared as {kind:string}).kind).toBe("snapshot");
 }
});

test("the execution source of a run resolves from the option, the manifest and the owner registry, and refuses what cannot run frozen",()=>{
 fixture.plans.forEach((row,index)=>{
  const files:Record<string,string>={"📋️build-owners.json":JSON.stringify({owners:[row.owner]}),[row.owner.manifest]:JSON.stringify({targets:{build:row.target}})};
  const run=()=>snapshotSourcePlanV1({root:"/checkout",operation:row.operation,...("choice" in row?{choice:row.choice as "live"}:{}),environment:{}},path=>files[path.replace("/checkout/","")]);
  if("refused" in row){expect(run).toThrow(fragment(row.refused as "source.unknown","en"));expect(run).toThrow(fragment(row.refused as "source.unknown","de"));return;}
  const plan=run();
  if(row.expect===null){expect(plan).toBeUndefined();return;}
  expect({kind:plan!.kind,from:plan!.from,roots:plan!.roots,outputs:plan!.outputs}).toEqual(row.expect as never);
  expect(oracle.outputs[index]).toEqual([...row.expect.outputs]);
 });
});

test("a Play release task of the real checkout resolves to a snapshot run with its declared roots and output",()=>{
 const plan=snapshotSourcePlanV1({root:checkout,operation:["run","@semio-tech/semio-tech-play:build","--configuration=release"]});
 expect(plan).toMatchObject({kind:"snapshot",from:"declared",task:"@semio-tech/semio-tech-play:build",outputs:["🏢️semio-tech/🎡️play/.🧾️store/build.json"]});
 expect(plan!.roots).toContain("media");
 expect(snapshotSourcePlanV1({root:checkout,operation:["run","@semio-tech/semio-tech-play:release-export","--configuration=release"]})?.outputs).toEqual(["🏢️semio-tech/🎡️play/dist/cdn"]);
 const manifest=JSON.parse(readFileSync(join(checkout,"🏢️semio-tech/🎡️play/📋️project.json"),"utf8")) as {targets:Record<string,{dependsOn?:string[];metadata?:{semio?:{release?:{prerequisites:string[]}}}}>};
 expect(manifest.targets.build!.metadata!.semio!.release!.prerequisites).toContain("@semio-tech/s-dev-composition:generate");
 expect(manifest.targets["release-verify"]!.dependsOn).toContain("@semio-tech/s-dev-composition:generate");
 expect(snapshotSourcePlanV1({root:checkout,operation:["run","@semio-tech/semio-tech-play:serve"]})).toBeUndefined();
});

test("the lane and the policy follow the declared roots",()=>{
 expect(snapshotSourceLaneV1([])).toBeUndefined();
 expect(snapshotSourceLaneV1(["media"])).toMatch(/^source-[0-9a-f]{8}$/u);
 expect(snapshotSourceLaneV1(["media"])).not.toBe(snapshotSourceLaneV1(["media","tests"]));
 expect(snapshotSourceLimitsV1(policy as SnapshotPolicyV1,[])).toBe(policy as SnapshotPolicyV1);
 expect(snapshotSourceLimitsV1(policy as SnapshotPolicyV1,["media","🏢️semio-tech"]).roots).toEqual([...policy.roots,"media"]);
});

test("publishing mirrors the declared outputs into the live tree, removes stale files, touches nothing else and hashes like Python",scratch(directory=>{
 const live=join(directory,"live"),snapshot=join(directory,"snapshot"),row=fixture.publication;
 write(live,row.live);write(snapshot,row.snapshot);
 const result=snapshotPublishOutputsV1({liveRoot:live,snapshotRoot:snapshot,outputs:row.outputs});
 expect(listing(live)).toEqual(row.afterLive);
 expect([...result.removed]).toEqual(row.removed);
 expect(Object.fromEntries(result.published)).toEqual(Object.fromEntries(Object.entries(oracle.hashes).filter(([path])=>path!=="src/code.ts")));
 expect(snapshotPublishOutputsV1({liveRoot:live,snapshotRoot:snapshot,outputs:["absent"]}).published.size).toBe(0);
}));

test("the front door runs a declared snapshot task in root mode on its own lane with its outputs, and --source=live keeps the digest mode",scratch(async directory=>{
 const owner={name:"@x/play",root:"p/play",manifest:"p/play/📋️project.json"};
 write(directory,{"📋️build-owners.json":JSON.stringify({owners:[owner]}),[owner.manifest]:JSON.stringify({targets:{build:{outputs:["{projectRoot}/.store/build.json"],metadata:{semio:{executionSource:{kind:"snapshot",roots:["media"]}}}}}})});
 const seen:{mode:string;lane?:string;publish?:readonly string[];roots:readonly string[]}[]=[],write_=process.stderr.write.bind(process.stderr);
 const capture=async(request:{mode:string;lane?:string;publish?:readonly string[]},_ports:unknown,limits?:SnapshotPolicyV1)=>{seen.push({mode:request.mode,...request.lane===undefined?{}:{lane:request.lane},...request.publish===undefined?{}:{publish:request.publish},roots:limits?.roots??[]});return {kind:"spawned" as const,code:7,receipt:{} as never};};
 const ports={capture:capture as never,wait:async()=>"skipped" as const,admit:(async(_args:unknown,_environment:unknown,body:(granted:object)=>Promise<unknown>)=>body({})) as never};
 let said="";process.stderr.write=((text:string)=>{said+=text;return true;}) as never;
 try{
  expect(await snapshotDoorV1(directory,["run","@x/play:build"],["run","@x/play:build"],{SEMIO_LANGUAGE:"en"},undefined,ports)).toBe(7);
  expect(await snapshotDoorV1(directory,["run","@x/play:build"],["run","@x/play:build"],{SEMIO_LANGUAGE:"en"},undefined,{...ports,source:"live"})).toBe(7);
 }finally{process.stderr.write=write_;}
 expect(seen[0]).toMatchObject({mode:"root",publish:["p/play/.store/build.json"]});
 expect(seen[0]!.lane).toMatch(/^source-/u);expect(seen[0]!.roots).toContain("media");
 expect(seen[1]!.mode).toBe("digest");expect(seen[1]!.lane).toBeUndefined();
 expect(said).toContain(fragment("source.chosen","en").slice(0,10));
}));

test("an execution source snapshot refuses capture failure while optional capture remains inline",scratch(async directory=>{
 const base=join(directory,"not-a-directory");writeFileSync(base,"x");
 const plan={kind:"snapshot" as const,from:"option" as const,task:"p:build",roots:[],outputs:[]};
 const request=snapshotDoorRequestV1(directory,["run","p:build"],["run","p:build"],{SEMIO_LANGUAGE:"en"},"root",join(directory,"entry.ts"),directory,plan);
 const ports={base,store:{} as never,heavyMembers:[],notice:()=>{}};
 await expect(snapshotRunV1(request,ports)).rejects.toThrow();
 const optional=snapshotDoorRequestV1(directory,["run","p:build"],["run","p:build"],{SEMIO_LANGUAGE:"en"},"root",join(directory,"entry.ts"),directory);
 expect(await snapshotRunV1(optional,ports)).toEqual({kind:"inline"});
}));

test("generated targets resolve by name from the family table exactly as an independent regex oracle reads it, and the snapshot plan accepts them",()=>{
 fixture.generated.forEach((row,index)=>{
  const mine=row.declared?undefined:snapshotGeneratedTargetV1(row.owner,row.target);
  const expected=row.outputs===null?null:row.outputs.map(output=>output==="{receipt}"?storeReceiptOutputV1((row as {receipt:string}).receipt):output);
  expect(mine?.outputs??null).toEqual(expected);
  expect(oracle.generated[index]).toEqual(row.outputs);
 });
 const owner={name:"@semio-tech/framework-os-dev",root:"d",manifest:"d/📋️project.json"},files={"📋️build-owners.json":JSON.stringify({owners:[owner]}),[owner.manifest]:JSON.stringify({targets:{declared:{outputs:["{projectRoot}/o"]}}})};
 const plan=(task:string,choice?:"snapshot")=>snapshotSourcePlanV1({root:"/c",operation:["run",task],...choice?{choice}:{},environment:{}},path=>files[path.replace("/c/","")]);
 expect(plan(owner.name+":activate-cad-react-prototype","snapshot")).toMatchObject({kind:"snapshot",from:"option",roots:[],outputs:[".cache/b/p/m/browser/prototype/runtime/react/cad"]});
 expect(plan(owner.name+":declared","snapshot")!.outputs).toEqual(["d/o"]);
 expect(plan(owner.name+":activate-cad-react-prototype")).toBeUndefined();
 expect(()=>plan(owner.name+":nope","snapshot")).toThrow(fragment("source.unknown","en"));
});

test("the reuse key of a task and its roots equals an independent SHA-256 over the same JSON",()=>{
 fixture.reuse.keys.forEach((row,index)=>{
  expect(snapshotReuseKeyV1(row.task,row.roots)).toBe(row.key);expect(oracle.keys[index]).toBe(row.key);
 });
 expect(new Set(fixture.reuse.keys.map(row=>row.key)).size).toBe(fixture.reuse.keys.length);
});

test("the front door hands the pin to the capture, a typed pin refuses what it cannot reuse and the environment pin only asks",scratch(async directory=>{
 const owner={name:"@x/play",root:"p/play",manifest:"p/play/📋️project.json"};
 write(directory,{"📋️build-owners.json":JSON.stringify({owners:[owner]}),[owner.manifest]:JSON.stringify({targets:{build:{outputs:["{projectRoot}/.store/build.json"],metadata:{semio:{executionSource:{kind:"snapshot",roots:["media"]}}}},plain:{outputs:["{projectRoot}/o"]}}})});
 const seen:(unknown)[]=[],write_=process.stderr.write.bind(process.stderr);
 const capture=async(request:{retain?:unknown})=>{seen.push(request.retain);return {kind:"spawned" as const,code:7,receipt:{} as never};};
 const ports={capture:capture as never,wait:async()=>"skipped" as const,admit:(async(_args:unknown,_environment:unknown,body:(granted:object)=>Promise<unknown>)=>body({})) as never};
 let said="";process.stderr.write=((text:string)=>{said+=text;return true;}) as never;
 const door=(task:string,environment:NodeJS.ProcessEnv,extra:Record<string,unknown>={})=>snapshotDoorV1(directory,["run",task],["run",task],environment,undefined,{...ports,...extra});
 try{
  expect(await door("@x/play:build",{SEMIO_LANGUAGE:"en"})).toBe(7);
  expect(await door("@x/play:build",{SEMIO_LANGUAGE:"en"},{pin:"last"})).toBe(7);
  expect(await door("@x/play:build",{SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT_REUSE:"last"})).toBe(7);
  expect(await door("@x/play:build",{SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT_REUSE:"newest"})).toBe(7);
  said="";
  expect(await door("@x/play:build",{},{pin:"last",source:"live"})).toBe(2);
  expect(said).toContain(fragment("pin.needs","en"));expect(said).toContain(fragment("pin.needs","de"));
  expect(await door("@x/play:plain",{SEMIO_LANGUAGE:"de"},{pin:"last"})).toBe(2);
 }finally{process.stderr.write=write_;}
 const key=snapshotReuseKeyV1("@x/play:build",["media"]),base={key,task:"@x/play:build",roots:["media"]};
 expect(seen).toEqual([{...base,explicit:false},{...base,pin:"last",explicit:true},{...base,pin:"last",explicit:false},{...base,explicit:false}]);
}));
