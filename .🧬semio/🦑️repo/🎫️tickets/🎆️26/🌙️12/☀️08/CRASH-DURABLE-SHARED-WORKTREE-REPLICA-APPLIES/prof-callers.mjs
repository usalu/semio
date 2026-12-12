import {readFileSync} from "node:fs";
const p=JSON.parse(readFileSync(process.argv[2],"utf8"));const pat=new RegExp(process.argv[3]);
const byId=new Map(p.nodes.map(n=>[n.id,n]));const parent=new Map();for(const n of p.nodes)for(const c of n.children??[])parent.set(c,n.id);
const self=new Map();p.samples.forEach((id,i)=>self.set(id,(self.get(id)??0)+(p.timeDeltas[i]??0)));
const nm=n=>{const f=n.callFrame;return `${f.functionName||"(anon)"} ${decodeURIComponent(f.url).split("/").slice(-2).join("/")}:${f.lineNumber+1}`;};
const incl=new Map();const calc=id=>{const n=byId.get(id);let t=self.get(id)??0;for(const c of n.children??[])t+=calc(c);incl.set(id,t);return t;};calc(p.nodes[0].id);
for(const n of p.nodes){if(!pat.test(nm(n)))continue;const t=incl.get(n.id)/1000;if(t<500)continue;const chain=[];for(let c=n.id;c!==undefined;c=parent.get(c))chain.push(nm(byId.get(c)));console.log(Math.round(t)+"ms",chain.slice(0,12).join("  <-  "));}
