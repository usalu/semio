import {readFileSync} from "node:fs";
const p=JSON.parse(readFileSync(process.argv[2],"utf8"));const root=new RegExp(process.argv[3]);const maxDepth=Number(process.argv[4]??6),minMs=Number(process.argv[5]??300);
const byId=new Map(p.nodes.map(n=>[n.id,n]));const self=new Map();p.samples.forEach((id,i)=>self.set(id,(self.get(id)??0)+(p.timeDeltas[i]??0)));
const nm=n=>{const f=n.callFrame;return `${f.functionName||"(anon)"} ${decodeURIComponent(f.url).split("/").slice(-2).join("/")}:${f.lineNumber+1}`;};
const incl=new Map();const calc=id=>{const n=byId.get(id);let t=self.get(id)??0;for(const c of n.children??[])t+=calc(c);incl.set(id,t);return t;};calc(p.nodes[0].id);
const show=(id,d)=>{const n=byId.get(id);const t=incl.get(id);if(t/1000<minMs||d>maxDepth)return;console.log(" ".repeat(d)+Math.round(t/1000)+" "+nm(n));for(const c of [...(n.children??[])].sort((a,b)=>incl.get(b)-incl.get(a)))show(c,d+1);};
for(const n of p.nodes)if(root.test(nm(n))&&!(parentRoot(n)))show(n.id,0);
function parentRoot(n){return false;}
