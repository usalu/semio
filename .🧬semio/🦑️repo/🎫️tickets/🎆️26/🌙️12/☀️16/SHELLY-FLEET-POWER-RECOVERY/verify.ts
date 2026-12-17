import {join} from "node:path";
import {readFileSync} from "node:fs";
const [source,store]=process.argv.slice(2);
const {inventory}=await import(join(process.cwd(),source,"🟦️.ts"));
const root=join(store,"v1","fleet","power");
const {outlets,observers}=inventory(JSON.parse(readFileSync(join(root,"inventory.json"),"utf8")));
const pins=JSON.parse(readFileSync(join(import.meta.dir,"devices.json"),"utf8"));
for(const o of outlets.filter(o=>o.channel===0)){
 if(!pins.some(p=>p.id===o.id)||!/^192\.168\.178\.\d+$/.test(o.host))throw Error("unverified device");
 const rpc=async(method:string)=>(await fetch("http://"+o.host+"/rpc/"+method,{redirect:"error",signal:AbortSignal.timeout(3000)})).json();
 const info=await rpc("Shelly.GetDeviceInfo");
 if(info.id!==o.id)throw Error("identity mismatch");
 const cloud=await rpc("Cloud.GetConfig"),status=await rpc("Cloud.GetStatus");
 console.log(info.id,info.gen,info.auth_en,cloud.enable,status.connected);
 if(cloud.enable!==false||status.connected!==false)throw Error("cloud connected");
}
for(const who of observers){
 const snapshot=JSON.parse(readFileSync(join(root,who+".json"),"utf8"));
 const rows=outlets.map(o=>snapshot.outlets[o.id+"."+o.channel]);
 console.log(who,rows.filter(r=>r&&Number.isFinite(r.watts)&&r.at<=Date.now()&&Date.now()-r.at<=45000).length,rows.filter(r=>r.on).length,rows.filter(r=>r.safe).length);
}
