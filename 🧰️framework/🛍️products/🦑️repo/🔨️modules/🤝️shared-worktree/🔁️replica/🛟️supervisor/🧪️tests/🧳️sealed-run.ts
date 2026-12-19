/** 🧳️ A sealed upgrade request makes the real boot stage run the installed, content-addressed copy once before the worktree code, and removes the request so that a failing copy can never loop.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {bootModuleRelativeV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`supervisor-sealed-${label}-`));scratch.push(path);return path;};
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

test("the stage runs the sealed copy named by sealed-run.json before the worktree code and consumes the request",async()=>{
 const root=temp("root"),store=temp("store"),boot=join(root,".cache","f","boot"),digest="a".repeat(64);
 const module=bootModuleRelativeV1.split("/"),worktreeModule=join(root,...module),sealedModule=join(root,".cache","f","k",digest.slice(0,12),"files",...module);
 const files:{path:string;bytes:number;sha256:string}[]=[];
 for(const [base,name] of [[worktreeModule,"worktree"],[sealedModule,"sealed"]] as const)for(const [path,source] of [[["🔁️replica","⌨️command","🟦️.ts"],daemon(name)],...stubs] as [string[],string][]){
  mkdirSync(join(base,...path.slice(0,-1)),{recursive:true});writeFileSync(join(base,...path),source);
  if(name==="sealed")files.push({path:[...module,...path].join("/"),bytes:Buffer.byteLength(source),sha256:sha(source)});
 }
 writeFileSync(join(root,".cache","f","k",digest.slice(0,12),"sealed.json"),JSON.stringify({version:1,digest,createdMs:1,moduleRoot:module.join("/"),files}));
 mkdirSync(boot,{recursive:true});mkdirSync(join(store,"v1","origins","g1-test"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-test",groupId:"g1",storeRoot:store}));
 copyFileSync(join(import.meta.dir,"..","🟦️.ts"),join(boot,"stage.ts"));
 writeFileSync(join(boot,"sealed-run.json"),JSON.stringify({version:1,digest,wallMs:Date.now()}));
 const child=spawn(process.execPath,[join(boot,"stage.ts"),"run"],{env:{...process.env,SEMIO_FLEET_BOOT_ROOT:root,SEMIO_FLEET_BOOT_GRACE_MS:"2500",SEMIO_FLEET_BOOT_BEAT_MS:"100"},stdio:["ignore","pipe","pipe"]});
 let output="";child.stdout.on("data",chunk=>{output+=String(chunk);});child.stderr.on("data",chunk=>{output+=String(chunk);});
 try{
  await wait(()=>existsSync(join(root,"ran-sealed.txt")),60_000,`sealed ran\n${output}`);
  expect(existsSync(join(root,"ran-worktree.txt")),output).toBe(false);
  expect(existsSync(join(boot,"sealed-run.json"))).toBe(false);
  expect(readFileSync(join(root,"ran-sealed.txt"),"utf8")).toBe("1");
 }finally{child.kill("SIGTERM");await new Promise<void>(done=>{child.on("exit",()=>done());setTimeout(done,5000);});child.kill("SIGKILL");}
},90_000);
