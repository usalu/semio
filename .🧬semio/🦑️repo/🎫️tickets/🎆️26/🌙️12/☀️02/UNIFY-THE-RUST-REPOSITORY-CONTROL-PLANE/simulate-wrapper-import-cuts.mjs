/** 🔎️ Model closure changes by removing observed import edges without changing source. */
import {readFileSync,existsSync} from "node:fs";
import {resolve,dirname,extname,relative} from "node:path";
const root=process.cwd(),module="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache",roots=["📜️script.ts","🏁️entry.ts"].map(f=>resolve(module,f));
const loaders={".ts":"ts",".mts":"ts",".cts":"ts",".tsx":"tsx",".js":"js",".jsx":"jsx",".mjs":"js",".cjs":"js"},compilers=new Map(),edges=new Map(),seen=new Set(roots),queue=[...roots];
for(let i=0;i<queue.length;i++){
 const path=queue[i],loader=loaders[extname(path)]; if(!loader){edges.set(path,[]);continue;}
 const text=readFileSync(path,"utf8").replace(/^#![^\r\n]*/u,"");if(!compilers.has(loader))compilers.set(loader,new Bun.Transpiler({loader,target:"bun"}));
 const targets=new Set();const add=name=>{const target=resolve(dirname(path),name);if(!existsSync(target))return;targets.add(target);if(!seen.has(target)){seen.add(target);queue.push(target);}};
 for(const ref of compilers.get(loader).scanImports(text))if(ref.kind==="import-statement"&&/^\.{1,2}\//.test(ref.path))add(ref.path);
 for(const m of text.matchAll(/(["'])(\.{1,2}\/[^"'\\\r\n]+\.(?:[cm]?[jt]sx?|json))\1/gu))if(!/\.d\.[cm]?ts$/.test(m[2]))add(m[2]);
 edges.set(path,[...targets]);
}
const closure=drop=>{const found=new Set(roots),q=[...roots];for(let i=0;i<q.length;i++)for(const target of edges.get(q[i])??[]){if(drop(q[i],target)||found.has(target))continue;found.add(target);q.push(target);}return found;};
const base=closure(()=>false),candidates=[];
for(const from of base)for(const to of edges.get(from)??[]){
 const rel=relative(root,from),dst=relative(root,to);if(roots.includes(from)||/topology|warden|build\/⌨️command|📜️script\.ts|🔧️tools\/🐙️semio/.test(rel+" "+dst))candidates.push({from,to});
}
const results=candidates.map(({from,to})=>{const n=closure((a,b)=>a===from&&b===to).size;return {from:relative(root,from),to:relative(root,to),remaining:n,removed:base.size-n};}).filter(x=>x.removed).sort((a,b)=>b.removed-a.removed);
console.log(JSON.stringify({total:base.size,candidates:candidates.length,largest:results.slice(0,40)}));
