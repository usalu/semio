/** 🧗️ Asks whether the open files can get their declarations from the compiler one level after the other, each as source over the finished declarations of what it imports: the circles among open files and the number of levels. Built from declarations-per-file.mjs: makes the declaration text of every library, process and shared-worktree source by itself (`ts.transpileDeclaration`, no imports read) and says how many exports lack a written type, how large the import closures become when a check reads declarations in place of sources, time and memory. Writes nothing but its report. With OPEN_FILES=source a file with an export without a written type is read as source, as a check would have to do today. Usage: bun declarations-per-file.mjs [first n files], from the repository root. */
import {readdirSync,readFileSync,existsSync,statSync} from "node:fs";
import {dirname,join,normalize} from "node:path";
import ts from "/Users/ueli/Documents/semio/node_modules/typescript/lib/typescript.js";
const tops=["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library","🧰️framework/🔨️modules/🏃️process","🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"],skip=new Set(["node_modules","target","dist",".cache","🗑️generated",".git"]);
const walk=(folder,out=[])=>{for(const entry of readdirSync(folder,{withFileTypes:true})){if(entry.isDirectory()){if(!skip.has(entry.name))walk(join(folder,entry.name),out);}else if(/\.(ts|tsx|mts)$/.test(entry.name)&&!entry.name.startsWith("._"))out.push(join(folder,entry.name));}return out;};
const resolve=(from,to)=>{const base=normalize(join(dirname(from),to));for(const tail of ["",".ts",".tsx","/index.ts"]){const path=base+tail;if(existsSync(path)&&statSync(path).isFile()){if(/\.(m|c)?js$/.test(path)){const d=path.replace(/\.(m|c)?js$/,(_,k)=>".d."+(k??"")+"ts");return existsSync(d)?d:null;}return /\.(ts|tsx|mts|json)$/.test(path)?path:null;}}return null;};
const pattern=/(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s*)["'](\.{1,2}\/[^"'\n]+)["']/g,links=(path,text)=>new Set([...text.matchAll(pattern)].map(hit=>resolve(path,hit[1])).filter(Boolean));
const started=Date.now(),sources=walk(tops[0]).concat(walk(tops[1]),walk(tops[2])).slice(0,Number(process.argv[2])||undefined),graph=new Map(),codes=new Map(),open=new Map(),closed=new Map(),todo=[...sources];let bytes=0,failed=0,worst=0;
while(todo.length){
 const path=todo.pop();if(graph.has(path))continue;
 if(path.endsWith(".json")){graph.set(path,new Set());continue;}
 const text=readFileSync(path,"utf8");let out=text;
 if(!/\.d\.m?ts$/.test(path)){
  const at=Date.now();
  try{const made=ts.transpileDeclaration(text,{fileName:path,reportDiagnostics:true,compilerOptions:{isolatedDeclarations:true,declaration:true,target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,allowImportingTsExtensions:true,strict:true}});out=made.outputText;const wrong=(made.diagnostics??[]).filter(row=>row.code>=9000);if(wrong.length){open.set(path,wrong.length);for(const row of wrong)codes.set(row.code,(codes.get(row.code)??0)+1);}}
  catch{failed++;}
  worst=Math.max(worst,Date.now()-at);bytes+=out.length;
 }
 const next=links(path,out),full=open.has(path)?links(path,text):next;closed.set(path,next);graph.set(path,full);for(const to of full)if(!graph.has(to))todo.push(to);
}
const size=path=>{const seen=new Set([path]),stack=[path];for(const to of links(path,readFileSync(path,"utf8")))if(!seen.has(to)){seen.add(to);stack.push(to);if(!graph.has(to))graph.set(to,new Set());}stack.shift();while(stack.length)for(const to of graph.get(stack.pop())??[])if(!seen.has(to)){seen.add(to);stack.push(to);}return seen.size;};
const sample=sources.filter(path=>!/\.d\.m?ts$/.test(path)&&!path.includes("🧪️tests")&&!path.includes(".test.")&&!path.startsWith(tops[2])),into=new Map();


const index=new Map(),low=new Map(),on=new Set(),stack=[],parts=[],partOf=new Map();let n=0;
for(const root of graph.keys()){if(index.has(root))continue;const work=[[root,[...graph.get(root)],0]];index.set(root,n);low.set(root,n++);stack.push(root);on.add(root);
 while(work.length){const top=work.at(-1);if(top[2]<top[1].length){const w=top[1][top[2]++];if(!graph.has(w))continue;if(!index.has(w)){index.set(w,n);low.set(w,n++);stack.push(w);on.add(w);work.push([w,[...graph.get(w)],0]);}else if(on.has(w))low.set(top[0],Math.min(low.get(top[0]),index.get(w)));}
  else{work.pop();const v=top[0];if(work.length)low.set(work.at(-1)[0],Math.min(low.get(work.at(-1)[0]),low.get(v)));if(low.get(v)===index.get(v)){const part=[];for(;;){const w=stack.pop();on.delete(w);part.push(w);partOf.set(w,parts.length);if(w===v)break;}parts.push(part);}}}}
const level=[];for(let k=0;k<parts.length;k++){let below=0;for(const a of parts[k])for(const b of graph.get(a))if(partOf.get(b)!==k&&graph.has(b))below=Math.max(below,level[partOf.get(b)]??0);level[k]=below+(parts[k].some(p=>open.has(p))?1:0);}
const circles=parts.map(part=>[part.length,part.filter(p=>open.has(p)).length]).filter(([,o])=>o>1).sort((a,b)=>b[1]-a[1]),levels=new Map();parts.forEach((part,k)=>{const o=part.filter(p=>open.has(p)).length;if(o)levels.set(level[k],(levels.get(level[k])??0)+o);});
console.log(JSON.stringify({open:open.size,circlesWithSeveralOpenFiles:circles.length,largest:circles.slice(0,8),openInCircles:circles.reduce((s,[,o])=>s+o,0),levels:levels.size,openPerLevel:[...levels].sort((a,b)=>a[0]-b[0]).map(([,o])=>o)}));
