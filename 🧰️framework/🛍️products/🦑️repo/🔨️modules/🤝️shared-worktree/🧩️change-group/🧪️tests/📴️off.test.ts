/** 📴️ While the guard is off it opens nothing, on a worker and on the hub: no watcher, no journal index, no turn, no file, and the role loads no parser; what a former version left held is released once; `observe` opens them. The switch is decided as the shared vectors and their Python oracle say.
 * @see ../🛡️guard/🟦️.ts `runGuardV1`
 * @see ../🛡️guard/🎚️switch/🟦️.ts */
import {afterAll,expect,spyOn,test} from "bun:test";
import Ajv from "ajv";
import * as fs from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {typescriptFactsV1} from "../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {GUARD_SWITCH_PATH_V1,guardMachineV1,guardStateV1,guardTurnV1,runGuardV1,type GuardNoticeV1} from "../🛡️guard/🟦️.ts";
import {judgeGuardModeV1} from "../🛡️guard/🎚️switch/🟦️.ts";
import {groupEventsV1,openGroupsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🎚️switch.json";

const scratch:string[]=[],temp=():string=>{const path=fs.mkdtempSync(join(tmpdir(),"guard-off-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)fs.rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{fs.mkdirSync(dirname(join(root,path)),{recursive:true});fs.writeFileSync(join(root,path),text);};
const listing=(root:string):string[]=>(fs.readdirSync(root,{recursive:true}) as string[]).sort();
const switched=(mode:string):string=>JSON.stringify({mode,machines:["*"]});

async function opened(source:string|undefined):Promise<Readonly<{watchers:number;refreshed:number;processes:number;written:number;running:boolean}>>{
 const root=temp(),stop=new AbortController();let refreshed=0,running=true;
 if(source!==undefined)write(root,GUARD_SWITCH_PATH_V1,source);
 const before=listing(root),watched=spyOn(fs,"watch"),spawned=spyOn(Bun,"spawn");
 const run=runGuardV1(root,typescriptFactsV1,stop.signal,()=>{},{refresh:async()=>{refreshed++;},received:()=>false}).finally(()=>{running=false;});
 await Bun.sleep(300);
 write(root,"a/mine.ts",'import "./gone.ts";\n');
 if(source!==undefined&&["observe","hold"].includes(judgeGuardModeV1(source,guardMachineV1()))){for(const end=Date.now()+20_000;Date.now()<end&&listing(root).every(path=>before.includes(path)||path==="a"||path==="a/mine.ts");)await Bun.sleep(50);}
 else await Bun.sleep(1500);
 const found={watchers:watched.mock.calls.length,refreshed:Math.min(refreshed,1),processes:spawned.mock.calls.length,written:listing(root).filter(path=>!before.includes(path)&&path!=="a"&&path!=="a/mine.ts").length,running};
 stop.abort();await run;watched.mockRestore();spawned.mockRestore();
 return found;
}

for(const source of[switched("off"),switched("on"),switched("asked"),undefined])test(`with the switch ${source??"missing"} nothing is opened`,async()=>{
 expect(await opened(source)).toEqual({watchers:0,refreshed:0,processes:0,written:0,running:false});
},30_000);

test("observe still watches, asks the index and writes what it would hold",async()=>{
 const found=await opened(switched("observe"));
 expect([found.watchers>0,found.refreshed,found.written>0,found.running]).toEqual([true,1,true,true]);
},30_000);

test("what a former version left held is released once when the guard is off",async()=>{
 const root=temp(),notices:GuardNoticeV1[]=[],stop=new AbortController();
 write(root,GUARD_SWITCH_PATH_V1,switched("hold"));write(root,"ok.ts","export {};\n");
 guardTurnV1(root,guardStateV1(),["ok.ts"],typescriptFactsV1,{now:()=>1000});
 expect(openGroupsV1(groupEventsV1(root)).length).toBe(1);
 write(root,GUARD_SWITCH_PATH_V1,switched("off"));
 for(const _ of[1,2])await runGuardV1(root,typescriptFactsV1,stop.signal,notice=>notices.push(notice));
 expect([openGroupsV1(groupEventsV1(root)),notices.map(notice=>[notice.event,notice.path])]).toEqual([[],[["switched","ok.ts"]]]);
});

test("the role loads no parser and opens no courier while both switches are off, on a worker and on the hub",()=>{
 const sidecar=join(import.meta.dir,"..","..","..","📚️library","🏗️build","🌐️remote-execution","🛰️sidecar","🛡️guard","🟦️.ts");
 const loaded=(origin:string,mode:string):boolean=>{
  const root=temp();
  write(root,".cache/f/machine.json",JSON.stringify({originId:origin,storeRoot:temp()}));
  write(root,GUARD_SWITCH_PATH_V1,switched(mode));
  const code=`const {changeGuardV1}=await import(${JSON.stringify(sidecar)});const stop=new AbortController();void changeGuardV1({root:${JSON.stringify(root)},signal:stop.signal,write:()=>{}});const parser=()=>Object.keys(require.cache).some(key=>key.includes("typescript/lib"));for(const end=Date.now()+(${mode==="observe"?30000:3000});!parser()&&Date.now()<end;)await Bun.sleep(100);process.stdout.write(String(parser()));process.exit(0);`;
  return Bun.spawnSync([process.execPath,"-e",code],{env:{PATH:process.env.PATH??"",SEMIO_FLEET_ORIGIN:origin}}).stdout.toString()==="true";
 };
 expect([loaded("t1-m01","off"),loaded("t1-m01","asked"),loaded("t1-m01","observe")]).toEqual([false,false,process.platform!=="linux"]);
},60_000);

test("the switch is decided as the vectors say, and Python judges them the same",()=>{
 expect(new Ajv({strict:false}).compile({$ref:"#/definitions/GuardSwitchVectors",definitions:schema.definitions})(fixture)).toBe(true);
 for(const item of fixture.cases)expect([item.name,judgeGuardModeV1(item.source??undefined,item.machine)]).toEqual([item.name,item.mode]);
 expect(Bun.spawnSync(["python3","-I",join(import.meta.dir,"🎚️switch.py")]).exitCode).toBe(0);
});
