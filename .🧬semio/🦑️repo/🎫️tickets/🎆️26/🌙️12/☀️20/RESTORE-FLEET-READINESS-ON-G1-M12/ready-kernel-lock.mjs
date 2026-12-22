import {pathToFileURL} from "node:url";
import {resolve,join} from "node:path";
import {mkdirSync,rmSync} from "node:fs";
const module=resolve("🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts"),{preparePersistentPhysicalLockV1}=await import(pathToFileURL(module).href);
const dir=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/🗑️generated/kernel-lock");mkdirSync(dir,{recursive:true});let a,b;
try{a=preparePersistentPhysicalLockV1(join(dir,"lease.lock"));b=preparePersistentPhysicalLockV1(join(dir,"lease.lock"));const first=a.tryLock("exclusive"),overlap=b.tryLock("exclusive");a.close();a=undefined;const after=b.tryLock("exclusive");console.log(JSON.stringify({first,overlap,after}));if(!first||overlap||!after)process.exitCode=1;}finally{a?.close();b?.close();rmSync(dir,{recursive:true,force:true});}
