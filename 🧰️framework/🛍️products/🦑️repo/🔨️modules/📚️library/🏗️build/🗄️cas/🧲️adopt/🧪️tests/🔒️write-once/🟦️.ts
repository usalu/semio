/** 🔒️ Tests that a published dependency generation is write-once: while readers hold the stamps of the staged inputs of two generations that carry the same patch bytes (the shape that made the CAS adoption replace `patches/0.patch` by a clone, g1-server-918), concurrent adoption runs over the declared places of the real policy never change the inode, the modification time or the change time of any generation file, and still adopt a declared place (the control), so the guard is not a no-op. */
import {mkdirSync,mkdtempSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {adoptCasV1,casPlacesOfWorkspaceV1} from "../../🟦️.ts";
import {CAS_ADOPTION_V1} from "../../../🧬️schema/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratch=mkdtempSync(join(tmpdir(),"adopt-write-once-"));
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));

const stamp=(path:string):string=>{const row=statSync(path,{bigint:true});return JSON.stringify([row.dev,row.ino,row.mode,row.nlink,row.size,row.mtimeNs,row.ctimeNs].map(String));};

test("concurrent adoption runs never rewrite a file of a published dependency generation",async()=>{
 const workspace=join(scratch,"workspace"),root=join(scratch,"store"),old=new Date(fixture.clock-fixture.ageMs),bytes=Buffer.alloc(fixture.bytes,"p"),inputs:string[]=[],control:string[]=[];
 for(const generation of fixture.generations)for(const input of fixture.inputs){const path=join(workspace,...fixture.store.split("/"),generation,...input.split("/"));mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,bytes,{mode:0o600});utimesSync(path,old,old);inputs.push(path);}
 for(const name of fixture.control){const path=join(workspace,...fixture.controlStore.split("/"),name);mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,bytes,{mode:0o600});utimesSync(path,old,old);control.push(path);}
 const before=new Map(inputs.map(path=>[path,stamp(path)])),places=casPlacesOfWorkspaceV1(workspace,CAS_ADOPTION_V1.places),torn:string[]=[];
 let running=true;
 const reader=(async()=>{while(running){for(const path of inputs)if(stamp(path)!==before.get(path))torn.push(path);await new Promise(resolve=>setTimeout(resolve,1));}})();
 const runs=await Promise.all(fixture.runners.map(()=>adoptCasV1({root,places,now:()=>fixture.clock})));
 running=false;await reader;
 for(const path of inputs)expect(stamp(path),path).toBe(before.get(path)!);
 expect(torn).toEqual([]);
 expect(places.some(place=>inputs.some(path=>path.startsWith(place.directory+"/")))).toBe(false);
 expect(runs.reduce((sum,run)=>sum+run.scanned,0)).toBeGreaterThanOrEqual(control.length);
},30000);
