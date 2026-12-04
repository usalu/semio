import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {closeBuildOwnerAdmissionV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const oracle=()=>{const r=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(r.status,r.stderr).toBe(0);return JSON.parse(r.stdout);};
const foreign=Array.from({length:fixture.foreign},(_,i)=>"lib"+String(i).padStart(3,"0")),names=[...fixture.observed,fixture.producedOwner,...foreign];
const registry={version:1 as const,owners:names.map(name=>({name,root:"o/"+name,manifest:"o/"+name+"/📋️project.json",packages:[]})),catalogProviders:[]};
const inspect=async(owner:{name:string})=>({project:{name:owner.name,targets:{build:{}}},files:owner.name==="app"?[...foreign.map(name=>"o/"+name+"/src.ts"),fixture.producedFile]:[],dependencies:owner.name==="app"?["a","b","c"]:[]});
const selection={kind:"tasks" as const,tasks:[{project:"app",target:"build"}]};
const seal={produced:(file:string,owner:string)=>file===fixture.producedFile&&owner===fixture.producedOwner,digest:(file:string)=>"d:"+file};
const run=(port?:{produced:(file:string,owner:string)=>boolean;digest:(file:string)=>string|undefined})=>closeBuildOwnerAdmissionV1(selection,registry,inspect as any,undefined,undefined,undefined,undefined,undefined,port);

test("a 4-observed/600-read shape closes to the observed owners and the producer, equal to the oracle",async()=>{
 const expected=oracle(),got=await run(seal);
 expect(got.owners).toEqual(expected.sealed);
 expect(Object.keys(got.sealedFiles??{}).length).toBe(expected.sealedFiles);
 expect(got.sealedFiles!["o/lib007/src.ts"]).toBe("d:o/lib007/src.ts");
 expect(got.files).toContain("o/lib007/src.ts");
});

test("the produced file still admits its producer and sealing never changes the plan outputs of observed owners",async()=>{
 const sealed=await run(seal),legacy=await run(),expected=oracle();
 expect(sealed.owners).toContain(fixture.producedOwner);
 expect(legacy.owners).toEqual(expected.legacy);
 expect(sealed.targets).toEqual({app:["build"]});
 expect(legacy.targets).toEqual(sealed.targets);
 expect(sealed.owners.length).toBeLessThan(legacy.owners.length/50);
});

test("a file whose content cannot be sealed admits its owner, and a declared dependency admits its owner",async()=>{
 const none=await run({produced:()=>false,digest:file=>file.includes("lib001")?undefined:"d"});
 expect(none.owners).toContain("lib001");expect(none.owners).not.toContain("lib002");expect(none.sealedFiles!["o/lib001/src.ts"]).toBeUndefined();
});
