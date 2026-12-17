import { expect,test } from "bun:test";
import { existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync } from "node:fs";
import { join } from "node:path";
const registry="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json";
const worker=join(import.meta.dir,"provision-flight-worker.ts");
const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;
if(!scratch)throw Error("Ticket scratch directory required");
const prepare=()=>{mkdirSync(scratch,{recursive:true});const root=mkdtempSync(join(scratch,"pf-"));const file=join(root,registry);mkdirSync(join(file,".."),{recursive:true});writeFileSync(file,JSON.stringify({implementation:{entries:{build:{script:"never-executed",prefix:[]}}}}));return root};
const child=(root:string,mode:string)=>Bun.spawn([process.execPath,worker,root,mode],{stdout:"ignore",stderr:"pipe"});
const waitStart=async(root:string)=>{for(let i=0;i<200&&!existsSync(join(root,"started"));i++)await Bun.sleep(10);expect(existsSync(join(root,"started"))).toBe(true)};
for(const mode of ["success","fail"]){test("real cross-process flight "+mode,async()=>{const root=prepare();try{const first=child(root,mode);await waitStart(root);const second=child(root,"success");expect(await first.exited).toBe(mode==="fail"?1:0);expect(await second.exited).toBe(0);expect(readFileSync(join(root,"calls"),"utf8").trim().split("\n")).toEqual(mode==="fail"?["fail","success"]:["success"])}finally{rmSync(root,{recursive:true,force:true})}},15000)}
test("queued caller cancels without starting provisioning",async()=>{const root=prepare();try{const first=child(root,"success");await waitStart(root);const second=child(root,"waiting");for(let i=0;i<200&&!existsSync(join(root,"ready-waiting"));i++)await Bun.sleep(10);expect(existsSync(join(root,"ready-waiting"))).toBe(true);await Bun.sleep(100);second.kill("SIGTERM");expect(await second.exited).toBe(130);expect(await first.exited).toBe(0);expect(readFileSync(join(root,"calls"),"utf8").trim()).toBe("success")}finally{rmSync(root,{recursive:true,force:true})}},15000);
