import{expect,test}from"bun:test";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{captureOwnedCommandV1}from"../../../../../../🎛️owned-execution/🟦️.ts";
import{createNativeImageBackingProbeV1}from"../../../../🍎️image/🔁️detach/🟦️.ts";
import{ownedNativeImageRunnerV1}from"../../🟦️.ts";

/** 🏃️ Contract: the owned image runner forwards the accepted exit statuses, so the backing probe answers "free" for a file nobody holds (`lsof` status 1) and "held" for a file a process has open, agreeing with a Python `lsof` oracle.
 * @see ../../🟦️.ts */
test("the accepted statuses of the caller reach the owned execution",async()=>{
 const seen:unknown[]=[];
 const run=ownedNativeImageRunnerV1("/cwd",{output:{maximumBytes:1,maximumLines:1}},(async(program:string,args:readonly string[],cwd:string,options:unknown)=>{seen.push([program,[...args],cwd,options]);return"";}) as unknown as typeof captureOwnedCommandV1);
 await run("lsof",["-F","pc"],undefined,{acceptedStatuses:[0,1]});await run("hdiutil",["info"]);
 expect(seen).toEqual([["lsof",["-F","pc"],"/cwd",{output:{maximumBytes:1,maximumLines:1},acceptedStatuses:[0,1]}],["hdiutil",["info"],"/cwd",{output:{maximumBytes:1,maximumLines:1}}]]);
});

test("a backing that nobody holds is free and one a process holds is held",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-backing-")),image=join(directory,"fixed.dmg");
 try{
  writeFileSync(image,"x");
  const probe=createNativeImageBackingProbeV1({image,run:ownedNativeImageRunnerV1(directory,{output:{maximumBytes:4194304,maximumLines:65536}})});
  const oracle=()=>spawnSync("python3",["-I","-c","import subprocess,sys\nr=subprocess.run(['lsof','-F','p','--',sys.argv[1]],capture_output=True,text=True)\nprint(1 if r.stdout.strip() else 0)",image],{encoding:"utf8"}).stdout.trim()==="1";
  expect(oracle()).toBe(false);expect(await probe.held()).toBe(false);
  const holder=Bun.spawn(["python3","-I","-c","import sys,time\nf=open(sys.argv[1])\nprint('ready',flush=True)\ntime.sleep(30)",image],{stdout:"pipe"});
  try{
   const reader=holder.stdout.getReader();await reader.read();
   expect(oracle()).toBe(true);expect(await probe.held()).toBe(true);
  }finally{holder.kill();await holder.exited;}
 }finally{rmSync(directory,{recursive:true,force:true});}
});
