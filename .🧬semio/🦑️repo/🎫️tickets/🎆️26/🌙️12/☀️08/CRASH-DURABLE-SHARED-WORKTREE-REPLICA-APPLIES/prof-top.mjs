import {readFileSync} from "node:fs";
const p=JSON.parse(readFileSync(process.argv[2],"utf8"));
const byId=new Map(p.nodes.map(n=>[n.id,n]));const self=new Map();
const dt=p.timeDeltas;let total=0;
p.samples.forEach((id,i)=>{const d=dt[i]??0;total+=d;self.set(id,(self.get(id)??0)+d);});
const agg=new Map();
for(const [id,t] of self){const n=byId.get(id),f=n.callFrame,k=`${f.functionName||"(anon)"} ${f.url.split("/").slice(-2).join("/")}:${f.lineNumber}`;agg.set(k,(agg.get(k)??0)+t);}
console.log("total ms",Math.round(total/1000));
[...agg].sort((a,b)=>b[1]-a[1]).slice(0,Number(process.argv[3]??25)).forEach(([k,t])=>console.log(String(Math.round(t/1000)).padStart(7),k));
