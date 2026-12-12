import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {PROFILE_POLICY_V1,captureCpuProfileV1,parseProfileRequestV1,profileOnceV1,watchProfileRequestV1} from "../🟦️.ts";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"replica-profile-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const ajv=new Ajv({strict:false});ajv.addSchema(schema);
const validate=(name:string,value:unknown):boolean=>ajv.validate(`${schema.$id}#/definitions/${name}`,value) as boolean;

test("a request is accepted exactly when the schema accepts it",()=>{
 const rows:unknown[]=[{version:1,id:"a-1",seconds:1},{version:1,id:"a-1",seconds:300},{version:1,id:"A",seconds:1},{version:1,id:"a",seconds:0},{version:1,id:"a",seconds:301},{version:1,id:"a",seconds:1.5},{version:2,id:"a",seconds:1},{version:1,id:"a",seconds:1,extra:true},{version:1,id:"../x",seconds:1}];
 for(const row of rows)expect({row,value:parseProfileRequestV1(JSON.stringify(row))!==undefined}).toEqual({row,value:validate("ProfileRequest",row)});
 expect(parseProfileRequestV1("{")).toBeUndefined();
 expect(parseProfileRequestV1("[]")).toBeUndefined();
});

test("a request is taken once, answered with a profile and a valid result",async()=>{
 const directory=temp(),request=join(directory,PROFILE_POLICY_V1.requestFile);
 expect(await profileOnceV1(directory)).toBeUndefined();
 writeFileSync(request,JSON.stringify({version:1,id:"run-1",seconds:1}));
 const seen:number[]=[],result=await profileOnceV1(directory,undefined,async seconds=>{seen.push(seconds);return {nodes:[]};});
 expect(seen).toEqual([1]);
 expect(result?.state).toBe("done");
 expect(validate("ProfileResult",JSON.parse(readFileSync(join(directory,"profiles","run-1.json"),"utf8")))).toBe(true);
 expect(existsSync(join(directory,"profiles","run-1.cpuprofile"))).toBe(true);
 expect(existsSync(request)).toBe(false);
 expect(await profileOnceV1(directory)).toBeUndefined();
});

test("a malformed request and a failing capture are answered as failed in both languages",async()=>{
 const directory=temp(),request=join(directory,PROFILE_POLICY_V1.requestFile);
 writeFileSync(request,"nonsense");
 expect((await profileOnceV1(directory))?.state).toBe("failed");
 writeFileSync(request,JSON.stringify({version:1,id:"bad",seconds:1}));
 const result=await profileOnceV1(directory,undefined,async()=>{throw Error("no sampler");});
 expect(result?.state).toBe("failed");
 expect(result?.message).toContain(" / ");
 expect(validate("ProfileResult",result)).toBe(true);
});

test("the watcher answers a request that arrives later and stops on abort",async()=>{
 const directory=temp(),stop=new AbortController();
 const watching=watchProfileRequestV1(directory,stop.signal,async()=>({nodes:[]}),10);
 writeFileSync(join(directory,PROFILE_POLICY_V1.requestFile),JSON.stringify({version:1,id:"later",seconds:1}));
 for(let turn=0;turn<200&&!existsSync(join(directory,"profiles","later.json"));turn++)await Bun.sleep(10);
 expect(existsSync(join(directory,"profiles","later.json"))).toBe(true);
 stop.abort();
 await watching;
});

test("the runtime inspector produces a real CPU profile",async()=>{
 const stop=new AbortController(),profile=captureCpuProfileV1(1,stop.signal);
 for(let index=0;index<2e6;index++);
 stop.abort();
 expect(Object.keys((await profile) as object)).toContain("nodes");
});
