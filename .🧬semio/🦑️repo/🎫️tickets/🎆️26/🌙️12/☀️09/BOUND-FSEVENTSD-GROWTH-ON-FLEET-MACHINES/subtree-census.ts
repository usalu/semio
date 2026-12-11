/** 📊️ Counts FSEvents below one root for N seconds by the first <depth> components with digits and hex runs collapsed, to name the writers. Usage: bun subtree-census.ts <root> <seconds> <depth> <out.json> */
import {watch,writeFileSync} from "node:fs";
const [root,seconds,depth,out]=process.argv.slice(2) as [string,string,string,string];
const counts=new Map<string,number>();let total=0;
const shape=(p:string):string=>p.split("/").slice(0,Number(depth)).map(s=>s.replace(/[0-9a-f]{6,}/g,"<hex>").replace(/\d+/g,"#")).join("/");
const w=watch(root,{recursive:true},(k,name)=>{if(name==null)return;total++;const key=`${k} ${shape(String(name))}`;counts.set(key,(counts.get(key)??0)+1);});
setTimeout(()=>{w.close();writeFileSync(out,JSON.stringify({root,seconds:Number(seconds),total,rows:[...counts].sort((a,b)=>b[1]-a[1]).slice(0,60)},null,1));process.exit(0);},Number(seconds)*1000);
