import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {spawnSync} from "node:child_process";
import fixture from "./content.json" with {type:"json"};
import {snapshotFillHashesV1} from "../🟦️.ts";

test("copied files stream their bytes and links retain their portable targets",async()=>{
 const root=mkdtempSync(join(tmpdir(),"snapshot-hashes-")),copied=join(root,"copy");
 mkdirSync(copied);
 try{
  const entries:Record<string,[string,string|null]>=Object.create(null);
  for(const [name,value] of Object.entries(fixture.files)){writeFileSync(join(copied,name),value);entries[name]=["0:0:0:-:",null];}
  const targets={relative:fixture.links.relative,inside:join(root,fixture.links.inside),outside:resolve(root,fixture.links.outside)};
  for(const [name,target] of Object.entries(targets))entries[name]=["0:0:0:-:"+target,null];
  const oracle=spawnSync("python3",["-I","-c","import json,sys,hashlib;print(json.dumps({k:hashlib.sha256(v.encode()).hexdigest() for k,v in json.loads(sys.argv[1]).items()}))",JSON.stringify(fixture.files)],{encoding:"utf8"});
  expect(oracle.status).toBe(0);
  await snapshotFillHashesV1(copied,root,entries,Object.keys(entries));
  const result=Object.fromEntries(Object.entries(entries).map(([name,value])=>[name,value[1]]));
  expect(result).toEqual({...JSON.parse(oracle.stdout),relative:"link:../other",inside:"link:@root/sub/file",outside:"link:"+targets.outside});
  entries.missing=["0:0:0:-:",null];
  await expect(snapshotFillHashesV1(copied,root,entries,["missing"])).rejects.toThrow();
  await expect(snapshotFillHashesV1(copied,root,entries,["text"],AbortSignal.abort(Error("stop hashing")))).rejects.toThrow("stop hashing");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("refreshed source hashing uses the issued parent and rejects foreign authority",async()=>{
 const routing=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const parent=routing.createScriptProcessEnvelope({version:1,owner:"fixture:snapshot-parent",maximumElapsedMilliseconds:600000},{fixture:"parent"},Date.now());
 const foreign=routing.createScriptProcessEnvelope({version:1,owner:"fixture:foreign",maximumElapsedMilliseconds:600000},{fixture:"foreign"},Date.now());
 const keys=["SEMIO_ADMITTED_SOURCE_FILE_OBSERVATION_V2","SEMIO_TOOL_SOURCE_SNAPSHOT",routing.SCRIPT_PROCESS_INVOCATION_ENV],saved=Object.fromEntries(keys.map(key=>[key,process.env[key]]));
 try{
  process.env.SEMIO_ADMITTED_SOURCE_FILE_OBSERVATION_V2="1";process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=process.execPath;process.env[routing.SCRIPT_PROCESS_INVOCATION_ENV]=JSON.stringify(foreign);
  await routing.withScriptProcessEnvelope(parent,async owner=>{
   const environment=routing.scriptInvocationEnvironment(owner,process.env);
   await snapshotFillHashesV1("/","/",{},[],undefined,undefined,environment);
   await expect(snapshotFillHashesV1("/","/",{},[],undefined,undefined,process.env)).rejects.toThrow("Nested Original process envelope must preserve its actual parent");
  });
 }finally{for(const key of keys){if(saved[key]===undefined)delete process.env[key];else process.env[key]=saved[key];}}
});
