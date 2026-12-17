import {join} from "node:path";
import {readFileSync} from "node:fs";
const [source,root]=process.argv.slice(2);
const {disableUnprovisionedCloud,readPlug}=await import(join(process.cwd(),source,"🔌️shelly","🟦️.ts"));
const {outlets}=JSON.parse(readFileSync(join(root,"inventory.json"),"utf8"));
const pins=JSON.parse(readFileSync(join(import.meta.dir,"devices.json"),"utf8"));
if(outlets.length!==22||outlets.some((o,i)=>o.name!==pins[i].name||o.id!==pins[i].id||o.channel!==pins[i].channel))throw Error("inventory changed");
for(const o of outlets.filter(o=>o.channel===0)){
 const device=outlets.filter(p=>p.id===o.id).map(p=>({...p,password:"",name:p.name??undefined}));
 async function relays(){
  const states=[];
  for(const p of device)states.push((await readPlug(p,AbortSignal.timeout(6000))).on);
  return states.join(",");
 }
 const before=await relays();
 try{await disableUnprovisionedCloud(device[0],AbortSignal.timeout(7000));}catch(e){console.log(o.id,e.message);}
 await Bun.sleep(1200);
 const cloud=async method=>(await fetch("http://"+o.host+"/rpc/Cloud.Get"+method,{redirect:"error",signal:AbortSignal.timeout(3000)})).json();
 const after=await relays();
 console.log(o.id,(await cloud("Config")).enable,(await cloud("Status")).connected,before,after);
 if(before!==after)throw Error("relay mismatch");
}
