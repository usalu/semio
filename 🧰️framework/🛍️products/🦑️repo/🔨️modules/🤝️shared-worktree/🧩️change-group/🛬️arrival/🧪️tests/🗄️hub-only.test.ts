/** 🗄️ This part runs on the group server only: on any other origin it opens no watcher, starts no process, writes nothing and ends at once.
 * @see ../🔌️adapters/🟦️.ts `runArrivalV1` */
import {afterAll,expect,spyOn,test} from "bun:test";
import * as fs from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {runArrivalV1} from "../🔌️adapters/🟦️.ts";

const scratch:string[]=[],temp=():string=>{const path=fs.mkdtempSync(join(tmpdir(),"hub-only-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)fs.rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{fs.mkdirSync(dirname(join(root,path)),{recursive:true});fs.writeFileSync(join(root,path),text);};
const listing=(root:string):string[]=>(fs.readdirSync(root,{recursive:true}) as string[]).sort();

for(const origin of["t1-m01","t1-m21"])test(`on ${origin} nothing is opened`,async()=>{
 const root=temp(),store=temp(),stop=new AbortController(),said:string[]=[];
 write(root,".cache/f/machine.json",JSON.stringify({originId:origin,storeRoot:store}));
 const before=[listing(root),listing(store)],watched=spyOn(fs,"watch"),spawned=spyOn(Bun,"spawn");
 let running=true;
 const ran=runArrivalV1(root,stop.signal,line=>said.push(line.en)).finally(()=>{running=false;});
 await Bun.sleep(300);
 const found=[running,watched.mock.calls.length,spawned.mock.calls.length,said.length];
 stop.abort();await ran;watched.mockRestore();spawned.mockRestore();
 expect([...found,listing(root),listing(store)]).toEqual([false,0,0,0,...before]);
});
