import {existsSync,readFileSync,writeFileSync,renameSync} from "node:fs";
import {join,resolve} from "node:path";
const [root,id,wantedEpoch,wantedGeneration]=process.argv.slice(2),{preparePersistentPhysicalLockV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts")),{wardenProcessStartV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📖️process/🟦️.ts"));
const result=(status,extra={})=>writeFileSync(join(root,`result-${id}`),JSON.stringify({status,...extra}));
const gate=preparePersistentPhysicalLockV1(join(root,"authority.gate"));
try{
 if(!gate.tryLock()){result("locked");process.exitCode=0;}
 else{
  gate.verify();const path=join(root,"authority.json"),before=readFileSync(path,"utf8"),state=JSON.parse(before);
  if(!Number.isSafeInteger(state.epoch)||state.epoch!==Number(wantedEpoch)||state.generation!==wantedGeneration||!Number.isInteger(state.pid)||typeof state.start!=="string"||!state.start){result("changed");}
  else{
   let dead=false;try{process.kill(state.pid,0);}catch(error){if(error.code==="ESRCH")dead=true;else throw error;}
   if(!dead)result("live");
   else{
    const start=wardenProcessStartV1(process.pid);if(!start)throw Error("successor birth unavailable");
    writeFileSync(join(root,`entered-${id}`),JSON.stringify({pid:process.pid,epoch:state.epoch}));
    const deadline=Date.now()+15000;while(!existsSync(join(root,`allow-${id}`))){if(Date.now()>deadline)throw Error("scratch barrier timeout");await Bun.sleep(10);}
    gate.verify();if(readFileSync(path,"utf8")!==before)throw Error("authority changed under held gate");
    const next={epoch:state.epoch+1,generation:state.generation,pid:process.pid,start},tmp=join(root,`state-${id}.tmp`);writeFileSync(tmp,JSON.stringify(next));gate.verify();renameSync(tmp,path);result("migrated",{epoch:next.epoch,pid:next.pid});
   }
  }
 }
}finally{gate.close();}
