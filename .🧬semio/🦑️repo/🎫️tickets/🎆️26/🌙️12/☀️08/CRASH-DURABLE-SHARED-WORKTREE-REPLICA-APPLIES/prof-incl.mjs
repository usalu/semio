import {readFileSync} from "node:fs";
const p=JSON.parse(readFileSync(process.argv[2],"utf8"));
const byId=new Map(p.nodes.map(n=>[n.id,n]));const parent=new Map();
for(const n of p.nodes)for(const c of n.children??[])parent.set(c,n.id);
const self=new Map();p.samples.forEach((id,i)=>self.set(id,(self.get(id)??0)+(p.timeDeltas[i]??0)));
const name=n=>{const f=n.callFrame;return `${f.functionName||"(anon)"} ${decodeURIComponent(f.url).split("/").slice(-2).join("/")}:${f.lineNumber+1}`;};
const incl=new Map();
for(const [id,t] of self){const seen=new Set();for(let c=id;c!==undefined;c=parent.get(c)){const k=name(byId.get(c));if(seen.has(k))continue;seen.add(k);incl.set(k,(incl.get(k)??0)+t);}}
const filt=process.argv[4]?new RegExp(process.argv[4]):null;
[...incl].filter(([k])=>!filt||filt.test(k)).sort((a,b)=>b[1]-a[1]).slice(0,Number(process.argv[3]??40)).forEach(([k,t])=>console.log(String(Math.round(t/1000)).padStart(7),k));
