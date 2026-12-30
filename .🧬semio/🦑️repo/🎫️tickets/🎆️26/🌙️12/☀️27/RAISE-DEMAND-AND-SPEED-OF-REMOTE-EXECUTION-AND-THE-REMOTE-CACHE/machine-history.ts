import {readdirSync,existsSync} from "node:fs";
import {readSeriesV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
const B="/Users/Shared/semio-store/v1/origins/",now=Date.now(),G=2**30,ids=["host.memory.available","host.swap.used","host.disk.free","warden.level","host.cpu.load"];
for(const o of readdirSync(B).filter(n=>/^g1-(m\d+|server)$/u.test(n)&&existsSync(B+n+"/metrics")).sort()){
 let m:any;try{m=readSeriesV1({directory:B+o+"/metrics",fromMs:now-6*36e5,toMs:now,ids}).metrics;}catch{continue;}
 const rows=(id:string,h:number)=>(m[id]??[]).filter((x:any)=>x[0]>=now-h*36e5&&x[3]>0);
 if(rows(ids[0]!,6).length===0)continue;
 const lo=(id:string,h:number)=>Math.min(...rows(id,h).map((x:any)=>Math.min(...x.slice(4,8)))),hi=(id:string,h:number)=>Math.max(...rows(id,h).map((x:any)=>Math.max(...x.slice(4,8))));
 const share=(h:number,level:number)=>{let t=0,a=0;for(const x of rows(ids[3]!,h)){t+=x[1];if(x[7]>=level)a+=x[1];}return Math.round(100*a/t);};
 const last=(id:string)=>{const r=rows(id,6);return r[r.length-1][7];};
 console.log(o,`avail GiB low 6h ${(lo(ids[0]!,6)/G).toFixed(1)} low 1h ${(lo(ids[0]!,1)/G).toFixed(1)} now ${(last(ids[0]!)/G).toFixed(1)} | swap high 6h ${(hi(ids[1]!,6)/G).toFixed(1)} now ${(last(ids[1]!)/G).toFixed(1)} | disk low 6h ${(lo(ids[2]!,6)/G).toFixed(1)} high ${(hi(ids[2]!,6)/G).toFixed(1)} now ${(last(ids[2]!)/G).toFixed(1)} | warden guard+ 6h ${share(6,1)}% 1h ${share(1,1)}%, danger 6h ${share(6,2)}% 1h ${share(1,2)}% | load now ${last(ids[4]!).toFixed(1)}`);
}
