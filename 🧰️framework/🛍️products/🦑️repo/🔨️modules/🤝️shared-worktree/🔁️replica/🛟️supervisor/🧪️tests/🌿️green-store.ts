/** 🌿️ A machine whose worktree code does not start moves to the green generation of the store when it is newer than its newest sealed snapshot, and keeps the sealed snapshot when it is not: the real boot stage over a throwaway worktree and store.
 * @see ../🟦️.ts `codeSourcePlanV1` */
import {afterAll,expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {bootModuleRelativeV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`supervisor-green-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const wait=async(until:()=>boolean,milliseconds:number,what:string):Promise<void>=>{const end=Date.now()+milliseconds;while(!until()){if(Date.now()>end)throw Error(`timed out: ${what}`);await Bun.sleep(50);}};
const daemon=(name:string)=>`import {writeFileSync} from "node:fs";
export async function runReplicaCommandV1(args,context){
 context.write('{"version":1,"event":"started"}');
 writeFileSync(context.environment.SEMIO_FLEET_BOOT_ROOT+"/ran-${name}.txt","1");
 await new Promise(done=>{context.signal.addEventListener("abort",()=>done(),{once:true});});
 return {exitCode:0};
}
`;
const stubs:[string[],string][]=[[["🛡️resilience","🟦️.ts"],"export const selfCheckV1=async()=>({ok:true,error:null});export const startRejectionV1=async()=>null;\n"],[["🩺️attest","🟦️.ts"],"export const codeDigestV1=async()=>\"fake\";\n"]];
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");

const slot=(base:string,digest:string):string=>base.endsWith(join("f","k"))?digest.slice(0,12):digest;
function seal(base:string,digest:string,name:string,createdMs:number):void{
 const at=join(base,slot(base,digest));
 const module=bootModuleRelativeV1.split("/"),files:{path:string;bytes:number;sha256:string}[]=[];
 for(const [path,source] of [[["🔁️replica","⌨️command","🟦️.ts"],daemon(name)],...stubs] as [string[],string][]){
  mkdirSync(join(at,"files",...module,...path.slice(0,-1)),{recursive:true});writeFileSync(join(at,"files",...module,...path),source);
  files.push({path:[...module,...path].join("/"),bytes:Buffer.byteLength(source),sha256:sha(source)});
 }
 writeFileSync(join(at,"sealed.json"),JSON.stringify({version:1,digest,createdMs,moduleRoot:module.join("/"),files}));
}

async function scenario(storeMs:number):Promise<{ran:string;output:string}>{
 const root=temp("root"),store=temp("store"),boot=join(root,".cache","f","boot"),local="1".repeat(64),green="2".repeat(64);
 seal(join(root,".cache","f","k"),local,"local",1000);
 seal(join(store,"v1","bootstrap","code"),green,"green",storeMs);
 writeFileSync(join(store,"v1","bootstrap","event-pins.json"),JSON.stringify({version:1,pins:{"1":green}}));
 mkdirSync(boot,{recursive:true});mkdirSync(join(store,"v1","origins","g1-test"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-test",groupId:"g1",storeRoot:store}));
 copyFileSync(join(import.meta.dir,"..","🟦️.ts"),join(boot,"stage.ts"));
 const child=spawn(process.execPath,[join(boot,"stage.ts"),"run"],{env:{...process.env,SEMIO_FLEET_BOOT_ROOT:root,SEMIO_FLEET_BOOT_GRACE_MS:"2500",SEMIO_FLEET_BOOT_BEAT_MS:"100"},stdio:["ignore","pipe","pipe"]});
 let output="";child.stdout.on("data",chunk=>{output+=String(chunk);});child.stderr.on("data",chunk=>{output+=String(chunk);});
 try{
  await wait(()=>existsSync(join(root,"ran-green.txt"))||existsSync(join(root,"ran-local.txt")),60_000,`a sealed daemon ran\n${output}`);
  expect(existsSync(join(root,"ran-worktree.txt")),output).toBe(false);
  return {ran:existsSync(join(root,"ran-green.txt"))?"green":"local",output};
 }finally{child.kill("SIGTERM");await new Promise<void>(done=>{child.on("exit",()=>done());setTimeout(done,5000);});child.kill("SIGKILL");}
}

test("a worktree that does not start runs the pinned store generation sealed after the newest local snapshot",async()=>{
 const found=await scenario(2000);
 expect(found.ran,found.output).toBe("green");
},90_000);

test("a pinned store generation sealed before the newest local snapshot does not replace it",async()=>{
 const found=await scenario(500);
 expect(found.ran,found.output).toBe("local");
},90_000);
