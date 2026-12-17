import {join} from "node:path";
import {stat,rename,writeFile} from "node:fs/promises";
import {setTimeout as delay} from "node:timers/promises";
const [source,store]=process.argv.slice(2);
const {monitor}=await import(join(source,"🟦️.ts"));
const {readDevice}=await import(join(source,"🔌️shelly","🟦️.ts"));
const {calibration}=await import(join(source,"📈️calibration","🟦️.ts"));
const veto=async()=>{throw Error("Read-only observer")};
const observe=monitor(store,"g1-server",join(import.meta.dir,"unarmed"),{readDevice,cyclePlug:veto,evidence:veto,now:Date.now});
const root=join(store,"v1","fleet","power");
let assessed=0;
for(;;){
 const beat=await stat(join(root,"g1-server.heartbeat")).catch(()=>null);
 if(beat&&Date.now()-beat.mtimeMs<30000)break;
 const at=Date.now();
 try{
  await observe(AbortSignal.timeout(14000));
  if(at-assessed>=900000){
   const report=await calibration(store,"g1-server",at);
   const path=join(root,"g1-server.calibration");
   await writeFile(path+".tmp",JSON.stringify(report),{mode:0o600});
   await rename(path+".tmp",path);
   assessed=at;
  }
 }catch{console.error("Observation incomplete",at);}
 await delay(Math.max(1000,Math.ceil((at+7500)/15000)*15000-Date.now()));
}
