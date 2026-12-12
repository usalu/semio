/** 🔬️ Contract: a request file makes the running daemon record a CPU profile of the asked length into its state directory; a malformed request is ignored.
 * @see ../🔬️profile/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PROFILE_REQUEST_POLICY_V1,profileSecondsV1,recordProfileV1,watchProfileRequestV1} from "../🔬️profile/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temp=():string=>{const path=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"profile-"));scratch.push(path);return path;};

test("only a closed request of 1 to 600 whole seconds is a request",()=>{
 expect(profileSecondsV1('{"seconds":30}')).toBe(30);
 for(const bad of ["","{}",'{"seconds":0}','{"seconds":601}','{"seconds":1.5}','{"seconds":"3"}',"[1]","not json"])expect(profileSecondsV1(bad)).toBeUndefined();
});

test("a profile of the running process is written as a Chrome CPU profile with samples",async()=>{
 const state=temp(),running=recordProfileV1(state,1);
 let sum=0;for(let index=0;index<3e7;index++)sum+=index%7;
 const file=await running;
 expect(file).toBeDefined();
 const profile=JSON.parse(readFileSync(file!,"utf8")) as {nodes:unknown[];samples:number[]};
 expect(profile.nodes.length).toBeGreaterThan(0);
 expect(profile.samples.length).toBeGreaterThan(0);
 expect(sum).toBeGreaterThan(0);
});

test("the request file is taken and answered by a profile in the profiles directory",async()=>{
 const state=temp(),controller=new AbortController(),request=join(state,PROFILE_REQUEST_POLICY_V1.file);
 watchProfileRequestV1(state,controller.signal);
 writeFileSync(request,'{"seconds":1}');
 for(let attempt=0;attempt<400&&!(existsSync(join(state,PROFILE_REQUEST_POLICY_V1.directory))&&readdirSync(join(state,PROFILE_REQUEST_POLICY_V1.directory)).some(name=>name.endsWith(".cpuprofile")));attempt++)await Bun.sleep(50);
 controller.abort();
 expect(existsSync(request)).toBe(false);
 expect(readdirSync(join(state,PROFILE_REQUEST_POLICY_V1.directory)).filter(name=>name.endsWith(".cpuprofile")).length).toBe(1);
},30_000);
