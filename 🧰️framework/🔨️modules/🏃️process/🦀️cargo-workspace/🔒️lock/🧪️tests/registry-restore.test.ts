import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {ensureCargoRegistryV1,type CargoLockPortV1} from "../🟦️.ts";

test("registry restores under custody before offline refusal or online fetch",async()=>{
 for(const offline of [true,false])for(const restored of ["complete","archive","none"] as const){
  const root=mkdtempSync(join(tmpdir(),"registry-restore-")),home=join(root,"home"),owner=join(root,"Cargo.toml"),manifest=join(root,"member/Cargo.toml"),events:string[]=[];let held=false;
  try{
   mkdirSync(join(root,"member"));writeFileSync(owner,"[workspace]\n");writeFileSync(manifest,"[package]\n");writeFileSync(join(root,"member/Cargo.lock"),"competing stale lock");const lock='version = 4\n\n[[package]]\nname = "foo"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "'+"a".repeat(64)+'"\n';writeFileSync(join(root,"Cargo.lock"),lock);
   const fill=(withIndex=true)=>{const cache=join(home,"registry/cache/index"),index=join(home,"registry/index/index/.cache/3/f");mkdirSync(cache,{recursive:true});mkdirSync(index,{recursive:true});writeFileSync(join(cache,"foo-1.0.0.crate"),"x");if(withIndex)writeFileSync(join(index,"foo"),"x");};
   const port:CargoLockPortV1={run:async args=>{events.push(args[0]!);if(args[0]==="locate-project")return{status:0,stdout:owner,stderr:""};expect(held).toBe(true);fill();return{status:0,stdout:"",stderr:""};},tryHold:async()=>{held=true;events.push("hold");return{release(){held=false;events.push("release");}};},pause:async()=>{},report:()=>{},restoreRegistry:async(actual)=>{expect(actual).toBe(lock);expect(held).toBe(true);events.push("restore");if(restored!=="none")fill(restored==="complete");}};
   const result=await ensureCargoRegistryV1({manifest,home,language:"en",offline},port).then(()=>"ok",()=>"refused");
   expect(result).toBe(offline&&restored!=="complete"?"refused":"ok");expect(events).toEqual(["locate-project","hold","restore",...(restored!=="complete"&&!offline?["fetch"]:[]),"release"]);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});


test("fleet restore errors fall back but cancellation is preserved",async()=>{
 const {attemptRepositoryRegistryRestoreV1}=await import("../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts");
 let cancelled=false;const check=()=>{if(cancelled)throw Error("cancelled");};
 await expect(attemptRepositoryRegistryRestoreV1(async()=>{throw Error("store unavailable");},check)).resolves.toBeUndefined();
 await expect(attemptRepositoryRegistryRestoreV1(async()=>{cancelled=true;throw Error("store unavailable");},check)).rejects.toThrow("cancelled");
});
