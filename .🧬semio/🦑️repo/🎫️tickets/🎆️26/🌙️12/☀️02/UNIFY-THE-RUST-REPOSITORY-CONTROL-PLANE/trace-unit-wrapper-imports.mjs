import {readFileSync,existsSync} from "node:fs";
import {resolve,dirname,extname,relative} from "node:path";
const root=process.cwd(),module="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache",todo=["📜️script.ts","🏁️entry.ts"].map(f=>resolve(module,f)),prev=new Map(todo.map(p=>[p,null])),special=new Set(),counts=new Map();
const loaders={".ts":"ts",".mts":"ts",".cts":"ts",".tsx":"tsx",".js":"js",".jsx":"jsx",".mjs":"js",".cjs":"js"},compilers=new Map();
for(let i=0;i<todo.length;i++){
 const path=todo[i],loader=loaders[extname(path)];if(!loader)continue;
 const text=readFileSync(path,"utf8").replace(/^#![^\r\n]*/u,"");
 if(!compilers.has(loader))compilers.set(loader,new Bun.Transpiler({loader,target:"bun"}));
 const add=(name,kind)=>{const target=resolve(dirname(path),name);if(!existsSync(target)||prev.has(target))return;prev.set(target,{path,kind});todo.push(target);};
 for(const ref of compilers.get(loader).scanImports(text))if(ref.kind==="import-statement"&&/^\.{1,2}\//.test(ref.path))add(ref.path,"import");
 const literals=process.argv.includes("--emitted")?compilers.get(loader).transformSync(text):text;
 for(const m of literals.matchAll(/(["'])(\.{1,2}\/[^"'\\\r\n]+\.(?:[cm]?[jt]sx?|json))\1/gu))if(!/\.d\.[cm]?ts$/.test(m[2]))add(m[2],"literal");
}
for(const p of todo){const group=relative(root,p).split("/").slice(0,5).join("/");counts.set(group,(counts.get(group)||0)+1);}
console.log(JSON.stringify({total:todo.length,groups:[...counts].sort((a,b)=>b[1]-a[1]).slice(0,20)}));
for(const pattern of ["🥾️worker-bootstrap-and-faults","📚️library/🏗️build/📜️script.ts","🔌️plugin/🌐️browser-bundle","🛠️dev/📸️cut"]){
 let p=todo.find(p=>p.includes(pattern));if(!p)continue;const chain=[];while(p){const edge=prev.get(p);chain.unshift([edge?.kind,relative(root,p)]);p=edge?.path;}console.log(JSON.stringify({pattern,chain}));
}
