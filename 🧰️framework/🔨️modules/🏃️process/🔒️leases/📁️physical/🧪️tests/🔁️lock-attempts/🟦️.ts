/** 🔁️ Contract: the physical lock answers "busy" only for the contention code and refuses only after a failure that persists. The error code of a failed lock call is read by a second foreign call, so anything that runs between the two (a garbage collection, a timer) may replace it; a failure whose code is not the contention code is therefore repeated up to the declared number of attempts before it is refused, and the refusal keeps the last code. The oracle is a scripted system: the sequence of codes the kernel answers with. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createPosixPhysicalLockBackendV1,createWindowsPhysicalLockBackendV1,physicalLockBackendV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import vector from "../🧫️fixtures/shared-modes.json";
import {runToolSyncV1} from "../../../../🧰️tools/🏃️run/🟦️.ts";

const protocol=schema.definitions.Protocol.const,win=schema.definitions.Windows.const;

test("POSIX refuses a hard link created after retention and at retention",()=>{
 if(!["darwin","linux"].includes(process.platform))return;
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Physical lock test artifact directory required");mkdirSync(root,{recursive:true});
 const directory=mkdtempSync(join(root,"physical-links-")),path=join(directory,"lock"),link=join(directory,"link");writeFileSync(path,"");
 const held=createPosixPhysicalLockBackendV1(),other=createPosixPhysicalLockBackendV1();
 try{
  held.retain(path);expect(held.tryLock("exclusive")).toBe(true);held.verify();
  const source="import os,sys\np,l=sys.argv[1:]\nprint(os.stat(p).st_nlink)\nos.link(p,l)\nprint(os.stat(p).st_nlink)";
  const run=runToolSyncV1("python",["-I","-c",source,path,link],{encoding:"utf8",caller:import.meta.url,timeout:10000});
  expect(run.status).toBe(0);expect(run.stdout.toString().trim().split(/\s+/)).toEqual(["1","2"]);
  expect(()=>held.verify()).toThrow();expect(()=>other.retain(path)).toThrow();
  rmSync(link);held.verify();
 }finally{held.close();other.close();rmSync(directory,{recursive:true,force:true});}
});

test("Windows shared and exclusive attempts use distinct kernel flags",()=>{
 const flags:number[]=[];const system={ptr:(view:ArrayBufferView)=>view,dlopen:()=>({close:()=>undefined,symbols:{CreateFileW:()=>100n,GetFileInformationByHandle:(_:bigint,bytes:Buffer)=>{bytes.writeUInt32LE(1,win.information.links);return 1;},CloseHandle:()=>1,UnlockFileEx:()=>1,LockFileEx:(_:bigint,mode:number)=>{flags.push(mode);return 1;},GetLastError:()=>0}})};
 const shared=createWindowsPhysicalLockBackendV1(system as never),exclusive=createWindowsPhysicalLockBackendV1(system as never);
 try{shared.retain("C:\\ws\\a.lock");exclusive.retain("C:\\ws\\a.lock");expect(shared.tryLock("shared")).toBe(true);expect(exclusive.tryLock("exclusive")).toBe(true);expect(flags).toEqual([1,3]);}finally{shared.close();exclusive.close();}
});

test("shared holders exclude a writer until both close, as observed by Python",()=>{
 if(!["darwin","linux","win32"].includes(process.platform))return;
 const{directory,path}=lockFile();
 const observe=(mode:string)=>{const result=runToolSyncV1("python",["-I",join(import.meta.dir,"🐍️oracle.py"),path,mode],{encoding:"utf8",caller:import.meta.url,timeout:10000});if(result.status!==0)throw Error(result.stderr.toString());return result.stdout.toString().trim()==="true";};
 const first=physicalLockBackendV1(),second=physicalLockBackendV1(),writer=physicalLockBackendV1();
 try{
  first.retain(path);second.retain(path);writer.retain(path);
  const actual=[first.tryLock("shared"),second.tryLock("shared"),observe("exclusive")];
  first.close();actual.push(observe("exclusive"));second.close();actual.push(writer.tryLock("exclusive"),observe("shared"));
  expect(actual).toEqual(vector);
 }finally{first.close();second.close();writer.close();rmSync(directory,{recursive:true,force:true});}
});

test("POSIX shared and exclusive attempts use distinct kernel modes",()=>{
 const{directory,path}=lockFile();const flags:number[]=[];
 const system={dlopen:()=>({close:()=>undefined,symbols:{flock:(_:number,mode:number)=>{flags.push(mode);return 0;},__error:()=>1}}),read:{i32:()=>0}};
 try{
  const shared=createPosixPhysicalLockBackendV1(system as never,"darwin","libc");shared.retain(path);expect(shared.tryLock("shared")).toBe(true);shared.close();
  const exclusive=createPosixPhysicalLockBackendV1(system as never,"darwin","libc");exclusive.retain(path);expect(exclusive.tryLock("exclusive")).toBe(true);exclusive.close();
  expect(flags).toEqual([5,8,6,8]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

function windows(locks:readonly boolean[],codes:readonly number[]){
 let call=0,asked=0;const system={ptr:(view:ArrayBufferView)=>view,dlopen:()=>({close:()=>undefined,symbols:{
  CreateFileW:()=>100n,GetFileInformationByHandle:(_:bigint,bytes:Buffer)=>{bytes.writeUInt32LE(1,win.information.links);return 1;},CloseHandle:()=>1,UnlockFileEx:()=>1,
  LockFileEx:()=>locks[Math.min(call++,locks.length-1)]?1:0,
  GetLastError:()=>codes[Math.min(asked++,codes.length-1)]!,
 }})};
 return{backend:createWindowsPhysicalLockBackendV1(system as never),calls:()=>call};
}

test("the number of attempts is declared and at least two, so one clobbered error code never decides",()=>{
 expect(protocol.attempts).toBeGreaterThanOrEqual(2);
});

test("Windows: contention answers busy at once, without a repeat",()=>{
 const{backend,calls}=windows([false],[win.contentionError]);backend.retain("C:\\ws\\a.lock");
 expect(backend.tryLock("exclusive")).toBe(false);expect(calls()).toBe(1);backend.close();
});

test("Windows: a clobbered error code is repeated, and the repeat decides: busy when the range is held, locked when it was free",()=>{
 const busy=windows([false,false],[0,win.contentionError]);busy.backend.retain("C:\\ws\\a.lock");
 expect(busy.backend.tryLock("exclusive")).toBe(false);expect(busy.calls()).toBe(2);busy.backend.close();
 const free=windows([false,true],[5]);free.backend.retain("C:\\ws\\a.lock");
 expect(free.backend.tryLock("exclusive")).toBe(true);expect(free.calls()).toBe(2);free.backend.close();
});

test("Windows: a failure that persists is refused after the declared attempts and keeps its code",()=>{
 const{backend,calls}=windows([false],[5]);backend.retain("C:\\ws\\a.lock");
 expect(()=>backend.tryLock("exclusive")).toThrow("admission failed (Windows error 5)");expect(calls()).toBe(protocol.attempts);backend.close();
});

function posix(results:readonly number[],errors:readonly number[]){
 let call=0,asked=0;const system={dlopen:()=>({close:()=>undefined,symbols:{flock:()=>results[Math.min(call++,results.length-1)]!,__error:()=>1}}),read:{i32:()=>errors[Math.min(asked++,errors.length-1)]!}};
 return{backend:createPosixPhysicalLockBackendV1(system as never,"darwin","libc"),calls:()=>call};
}
const lockFile=()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"lock-attempts-"))),path=join(directory,"a.lock");writeFileSync(path,"x");return{directory,path};};

test("POSIX: the same rules with errno: contention is busy at once, a clobbered errno is repeated, a persistent failure is refused",()=>{
 const{directory,path}=lockFile();
 try{
  const held=posix([-1],[protocol.contentionErrno.darwin]);held.backend.retain(path);expect(held.backend.tryLock("exclusive")).toBe(false);expect(held.calls()).toBe(1);
  const clobbered=posix([-1,-1],[0,protocol.contentionErrno.darwin]);clobbered.backend.retain(path);expect(clobbered.backend.tryLock("exclusive")).toBe(false);expect(clobbered.calls()).toBe(2);
  const free=posix([-1,0],[0]);free.backend.retain(path);expect(free.backend.tryLock("exclusive")).toBe(true);expect(free.calls()).toBe(2);
  const broken=posix([-1],[9]);broken.backend.retain(path);expect(()=>broken.backend.tryLock("exclusive")).toThrow("Physical compiler lock admission failed");expect(broken.calls()).toBe(protocol.attempts);
  for(const row of[held,clobbered,free,broken])row.backend.close();
 }finally{rmSync(directory,{recursive:true,force:true});}
});
