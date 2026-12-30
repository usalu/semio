import {existsSync,readdirSync,readFileSync} from "node:fs";
import {readSeriesV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
const B="/Users/Shared/semio-store/v1/origins/",text=readFileSync("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🗜️runtime/🔣️.json","utf8");
const ids=[...new Set([...text.matchAll(/"((?:exec|build\.units|cache\.refused|fleet\.offload|cache\.remote\.(?:ac|cas))[\w.-]+)"/gu)].map(m=>m[1]!))].sort();
const now=Date.now(),windows=[[26,20],[20,12],[12,6],[6,3],[3,1],[1,0]] as const;
const sums=new Map<string,number[]>(),per=new Map<string,Map<string,number>>();
for(const origin of readdirSync(B).filter(n=>/^g1-(m\d+|server)$/u.test(n)&&existsSync(B+n+"/metrics"))){
 for(let i=0;i<ids.length;i+=8){let got:any;try{got=readSeriesV1({directory:B+origin+"/metrics",fromMs:now-26*36e5,toMs:now,ids:ids.slice(i,i+8)}).metrics;}catch{continue;}
  for(const id of ids.slice(i,i+8))for(const row of got[id]??[]){const h=(now-row[0]!)/36e5,w=windows.findIndex(([a,b])=>h<=a&&h>b);if(w<0)continue;const s=sums.get(id)??sums.set(id,windows.map(()=>0)).get(id)!;s[w]!+=row[6]!;if(h<=6){const p=per.get(id)??per.set(id,new Map()).get(id)!;p.set(origin,(p.get(origin)??0)+row[6]!);}}}
}
console.log("per hour in windows",windows.map(([a,b])=>`-${a}..-${b}h`).join(" "));
for(const [id,s] of [...sums].filter(([,s])=>s.some(v=>v>0)).sort((a,b)=>b[1][5]!-a[1][5]!))console.log(id,s.map((v,i)=>(v/(windows[i]![0]-windows[i]![1])).toFixed(1)).join(" "),"| 6h top:",[...per.get(id)??[]].sort((a,b)=>b[1]-a[1]).slice(0,4).map(([o,v])=>o+" "+v).join(", "));
