/** 🚫️ Contract: a stale lock is refused with the lock command in both languages and no unlocked Cargo call is made.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{ensureCargoLockV1,CargoLockRefusedV1,type CargoLockPortV1}from"../../🟦️.ts";

test("a lock that cannot be refreshed minimally is refused with the lock command in both languages and no unlocked update is made",async()=>{
 const calls:string[][]=[],stale="error: the lock file /w/Cargo.lock needs to be updated but --locked was passed to prevent this";
 const port:CargoLockPortV1={run:async args=>{calls.push([...args]);return args[0]==="locate-project"?{status:0,stdout:"/w/Cargo.toml\n",stderr:""}:{status:101,stdout:"",stderr:stale};},tryHold:async()=>({release(){}}),pause:async()=>{},report:()=>{}};
 const failure=await ensureCargoLockV1({workspaceRoot:"/w",manifest:"/w/Cargo.toml",receiptDirectory:null,language:"en",offline:false,force:true},port).then(()=>null,error=>error);
 expect(failure).toBeInstanceOf(CargoLockRefusedV1);
 for(const text of[failure.texts.en,failure.texts.de])expect(text).toContain("repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path /w/Cargo.toml");
 expect(failure.texts.en).toContain("never rewrites");expect(failure.texts.de).toContain("schreibt nie");
 expect(calls.filter(call=>call[0]==="update").every(call=>call.includes("--locked"))).toBe(true);
 expect(calls.some(call=>call[0]==="metadata"&&call.includes("--offline")&&!call.includes("--locked"))).toBe(true);
});

test("a minimal refresh that changes a registry package restores the lock and refuses; a path-only change is kept",async()=>{
 const{mkdtempSync,readFileSync,rmSync,writeFileSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path");
 const root=mkdtempSync(join(tmpdir(),"semio-lock-minimal-")),lock=join(root,"Cargo.lock"),manifest=join(root,"Cargo.toml"),head='version = 4\n\n',registry='source = "registry+https://github.com/rust-lang/crates.io-index"\n';
 const base=head+'[[package]]\nname = "a"\nversion = "0.1.0"\n\n[[package]]\nname = "serde"\nversion = "1.0.200"\n'+registry+'\n';
 try{
  for(const[name,rewritten,kept]of[["path-only",base+'[[package]]\nname = "b"\nversion = "0.1.0"\n',true],["registry",base.replace("1.0.200","1.0.201"),false]]as const){
   writeFileSync(manifest,"[workspace]\n");writeFileSync(lock,base);let probes=0;
   const port:CargoLockPortV1={run:async args=>{
    if(args[0]==="locate-project")return{status:0,stdout:manifest+"\n",stderr:""};
    if(args[0]==="update"){probes++;return{status:probes>1&&kept?0:101,stdout:"",stderr:"error: cannot update the lock file"};}
    if(args[0]==="metadata"&&args.includes("--no-deps"))return{status:1,stdout:"",stderr:""};
    writeFileSync(lock,rewritten);return{status:0,stdout:"{}",stderr:""};
   },tryHold:async()=>({release(){}}),pause:async()=>{},report:()=>{}};
   const result=await ensureCargoLockV1({workspaceRoot:root,manifest,receiptDirectory:null,language:"en",offline:true,force:true},port).then(value=>value,error=>error);
   if(kept){expect(result,name).toBe("refreshed");expect(readFileSync(lock,"utf8"),name).toBe(rewritten);}
   else{expect(result,name).toBeInstanceOf(CargoLockRefusedV1);expect(result.texts.de,name).toContain("wiederhergestellt");expect(readFileSync(lock,"utf8"),name).toBe(base);}
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
