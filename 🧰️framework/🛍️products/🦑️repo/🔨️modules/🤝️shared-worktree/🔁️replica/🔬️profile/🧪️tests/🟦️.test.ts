import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PROFILE_POLICY_V1,captureCpuProfileV1,profileOnceV1,watchProfileRequestV1} from "../🟦️.ts";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"replica-profile-race-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const request=(directory:string,row:unknown):void=>writeFileSync(join(directory,PROFILE_POLICY_V1.requestFile),JSON.stringify(row));
const read=(directory:string,name:string):{state:string;id:string;message:string}=>JSON.parse(readFileSync(join(directory,PROFILE_POLICY_V1.directory,name),"utf8"));

test("two racing answerers capture a request once",async()=>{
 const directory=temp();request(directory,{version:1,id:"valid-1",seconds:1});
 let calls=0;const capture=async():Promise<unknown>=>{calls++;return {nodes:[],startTime:0,endTime:1};};
 await Promise.all([profileOnceV1(directory,new AbortController().signal,capture),profileOnceV1(directory,new AbortController().signal,capture)]);
 expect(calls).toBe(1);
 expect(read(directory,"valid-1.json").state).toBe("done");
 expect(JSON.parse(readFileSync(join(directory,PROFILE_POLICY_V1.directory,"valid-1.cpuprofile"),"utf8")).nodes).toEqual([]);
});

test("an out-of-bounds request is never captured and an aborted capture is answered as failed",async()=>{
 const directory=temp(),refuse=async():Promise<unknown>=>{throw Error("should not capture");};
 request(directory,{version:1,id:"../outside",seconds:301});
 const invalid=await profileOnceV1(directory,new AbortController().signal,refuse);
 expect(invalid?.state).toBe("failed");expect(invalid?.message).toContain(" / ");
 request(directory,{version:1,id:"cancelled",seconds:1});
 const stop=new AbortController();stop.abort();
 const aborted=await profileOnceV1(directory,stop.signal,async(_seconds,signal)=>{if(signal?.aborted)throw Error("aborted");return {};});
 expect(aborted?.state).toBe("failed");expect(read(directory,"cancelled.json").state).toBe("failed");
});

test("the inspector stops sampling when its owner aborts",async()=>{
 const stop=new AbortController(),started=Date.now(),pending=captureCpuProfileV1(30,stop.signal);
 setTimeout(()=>stop.abort(),20);
 expect(Array.isArray(((await pending) as {nodes?:unknown[]}).nodes)).toBe(true);
 expect(Date.now()-started).toBeLessThan(5000);
});

test("the watcher takes no request once its owner has aborted",async()=>{
 const directory=temp(),stop=new AbortController();stop.abort();
 const watching=watchProfileRequestV1(directory,stop.signal,async()=>({}),10);
 request(directory,{version:1,id:"after-abort",seconds:1});
 await watching;await Bun.sleep(60);
 expect(JSON.parse(readFileSync(join(directory,PROFILE_POLICY_V1.requestFile),"utf8")).id).toBe("after-abort");
});
