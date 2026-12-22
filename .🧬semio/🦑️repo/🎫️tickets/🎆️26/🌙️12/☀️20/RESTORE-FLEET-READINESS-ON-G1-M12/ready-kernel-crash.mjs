import {pathToFileURL} from "node:url";
import {resolve,join} from "node:path";
import {mkdirSync,rmSync} from "node:fs";
const module=resolve("🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts"),{preparePersistentPhysicalLockV1}=await import(pathToFileURL(module).href);
const dir=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/🗑️generated/kernel-crash"),file=join(dir,"lease.lock");mkdirSync(dir,{recursive:true});
if(process.argv[2]==="child"){const hold=preparePersistentPhysicalLockV1(file);if(!hold.tryLock("exclusive"))throw Error("child did not acquire");console.log("locked");setInterval(()=>{},1000);}else{
 const child=Bun.spawn([process.execPath,import.meta.path,"child"],{stdout:"pipe",stderr:"inherit"});const reader=child.stdout.getReader();let b;
 try{const received=await Promise.race([reader.read(),Bun.sleep(5000).then(()=>{throw Error("child timeout")})]);if(!new TextDecoder().decode(received.value).includes("locked"))throw Error("no child lock receipt");b=preparePersistentPhysicalLockV1(file);const during=b.tryLock("exclusive");child.kill("SIGKILL");await child.exited;const after=b.tryLock("exclusive");console.log(JSON.stringify({during,after}));if(during||!after)process.exitCode=1;}finally{child.kill("SIGKILL");await child.exited;b?.close();reader.releaseLock();rmSync(dir,{recursive:true,force:true});}}
