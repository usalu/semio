/** 📴️ While the courier is off it opens nothing, on a worker and on the hub: no journal index, no watcher, no process, no file, no beat; `observe` opens them. And the switch is decided as the shared vectors and their Python oracle say.
 * @see ../🔌️adapters/🟦️.ts `runCourierV1`
 * @see ../🎚️switch/🟦️.ts */
import {afterAll,expect,mock,spyOn,test} from "bun:test";
import Ajv from "ajv";
import * as fs from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import * as index from "../../📇️journal-index/🟦️.ts";
import {COURIER_POLICY_V1} from "../🟦️.ts";
import {judgeCourierModeV1} from "../🎚️switch/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🎚️switch.json";

const real=index.journalIndexV1;let indexes=0;
mock.module("../../📇️journal-index/🟦️.ts",()=>({...index,journalIndexV1:(...args:Parameters<typeof real>)=>{indexes++;return real(...args);}}));
const{runCourierV1}=await import("../🔌️adapters/🟦️.ts");
const scratch:string[]=[],temp=():string=>{const path=fs.mkdtempSync(join(tmpdir(),"courier-off-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)fs.rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{fs.mkdirSync(dirname(join(root,path)),{recursive:true});fs.writeFileSync(join(root,path),text);};
const listing=(root:string):string[]=>(fs.readdirSync(root,{recursive:true}) as string[]).filter(path=>!path.startsWith(".git/")).sort();

async function opened(origin:string,source:string|undefined):Promise<Readonly<{indexes:number;watchers:number;processes:number;written:number;running:boolean}>>{
 const root=temp(),store=temp(),stop=new AbortController();
 write(root,".cache/f/machine.json",JSON.stringify({originId:origin,storeRoot:store}));
 Bun.spawnSync(["git","-C",root,"init","-q"],{env:{PATH:process.env.PATH!,HOME:root}});
 if(source!==undefined)write(root,COURIER_POLICY_V1.switchPath,source);
 const before=[listing(root),listing(store)],watched=spyOn(fs,"watch"),spawned=spyOn(Bun,"spawn");
 indexes=0;
 let running=true;
 const run=runCourierV1(root,stop.signal,()=>{}).finally(()=>{running=false;});
 await Bun.sleep(1500);
 const found={indexes,watchers:watched.mock.calls.length,processes:spawned.mock.calls.length,written:listing(root).length+listing(store).length-before[0]!.length-before[1]!.length,running};
 stop.abort();await run;watched.mockRestore();spawned.mockRestore();
 return found;
}

for(const origin of["t1-m01","t1-server"])for(const source of['{"mode":"off"}','{"mode":"on"}',undefined])test(`${origin} with the switch ${source??"missing"} opens nothing`,async()=>{
 expect(await opened(origin,source)).toEqual({indexes:0,watchers:0,processes:0,written:0,running:false});
},30_000);

test("observe still opens the index, on a worker the watcher and git, and writes its sign of life",async()=>{
 const worker=await opened("t1-m01",'{"mode":"observe"}'),hub=await opened("t1-server",'{"mode":"observe"}');
 expect([worker.indexes,worker.watchers>0||process.platform==="linux",worker.processes>0,worker.written>0,worker.running]).toEqual([1,true,true,true,true]);
 expect([hub.indexes,hub.written>0,hub.running]).toEqual([1,true,true]);
},30_000);

test("the switch is decided as the vectors say, and Python judges them the same",()=>{
 expect(new Ajv({strict:false}).compile({$ref:"#/definitions/SwitchVectors",definitions:schema.definitions})(fixture)).toBe(true);
 for(const item of fixture.cases)expect([item.name,judgeCourierModeV1(item.source??undefined)]).toEqual([item.name,item.mode]);
 expect(Bun.spawnSync(["python3","-I",join(import.meta.dir,"🎚️switch.py")]).exitCode).toBe(0);
});
