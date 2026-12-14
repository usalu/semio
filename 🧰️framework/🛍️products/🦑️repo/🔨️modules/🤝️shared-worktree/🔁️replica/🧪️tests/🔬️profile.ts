/** 🔬️ Contract: a request file makes the running daemon record a CPU profile of the asked length into its state directory; a malformed request is ignored.
 * @see ../🔬️profile/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PROFILE_POLICY_V1,captureCpuProfileV1,parseProfileRequestV1,watchProfileRequestV1} from "../🔬️profile/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temp=():string=>{const path=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"profile-"));scratch.push(path);return path;};

test("only a closed version 1 request with a valid id and 1 to the maximum whole seconds is a request",()=>{
 expect(parseProfileRequestV1('{"version":1,"id":"a-1","seconds":30}')).toEqual({version:1,id:"a-1",seconds:30});
 for(const bad of ["","{}",'{"version":1,"id":"a","seconds":0}',`{"version":1,"id":"a","seconds":${PROFILE_POLICY_V1.maximumSeconds+1}}`,'{"version":1,"id":"a","seconds":1.5}','{"version":1,"id":"a","seconds":"3"}','{"version":1,"id":"../a","seconds":3}','{"version":1,"id":"a","seconds":3,"extra":1}','{"seconds":30}',"[1]","not json"])expect(parseProfileRequestV1(bad),bad).toBeUndefined();
});

test("a profile of the running process is a Chrome CPU profile with samples",async()=>{
 const running=captureCpuProfileV1(1);
 let sum=0;for(let index=0;index<3e7;index++)sum+=index%7;
 const profile=await running as {nodes:unknown[];samples:number[]};
 expect(profile.nodes.length).toBeGreaterThan(0);
 expect(profile.samples.length).toBeGreaterThan(0);
 expect(sum).toBeGreaterThan(0);
});

test("the request file is taken and answered by a profile in the profiles directory",async()=>{
 const state=temp(),controller=new AbortController(),request=join(state,PROFILE_POLICY_V1.requestFile);
 watchProfileRequestV1(state,controller.signal);
 writeFileSync(request,'{"version":1,"id":"first","seconds":1}');
 for(let attempt=0;attempt<400&&!(existsSync(join(state,PROFILE_POLICY_V1.directory))&&readdirSync(join(state,PROFILE_POLICY_V1.directory)).some(name=>name.endsWith(".cpuprofile")));attempt++)await Bun.sleep(50);
 controller.abort();
 expect(existsSync(request)).toBe(false);
 expect(readdirSync(join(state,PROFILE_POLICY_V1.directory)).filter(name=>name.endsWith(".cpuprofile")).length).toBe(1);
},30_000);
