/** 🪜️ Says how the closures shrink when the open exports get their written types in order of how many files import them (0, 10, 25, 50, 100, 200, 400, all files). Built from declarations-per-file.mjs: makes the declaration text of every library, process and shared-worktree source by itself (`ts.transpileDeclaration`, no imports read) and says how many exports lack a written type, how large the import closures become when a check reads declarations in place of sources, time and memory. Writes nothing but its report. With OPEN_FILES=source a file with an export without a written type is read as source, as a check would have to do today. Usage: bun declarations-per-file.mjs [first n files], from the repository root. */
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

for(const [a,bs] of graph)for(const b of bs)if(open.has(b))into.set(b,(into.get(b)??0)+1);
const order=[...open.keys()].sort((a,b)=>(into.get(b)??0)-(into.get(a)??0));let done=0,exports=0;
for(const step of [0,10,25,50,100,200,400,order.length]){for(;done<step;done++){graph.set(order[done],closed.get(order[done]));exports+=open.get(order[done]);}
 const sizes=sample.map(size).sort((a,b)=>a-b),q=share=>sizes[Math.floor((sizes.length-1)*share)];console.log(`${step} files (${exports} exports): median ${q(.5)}, 90 % ${q(.9)}, 99 % ${q(.99)}, highest ${sizes.at(-1)}, over 1000: ${sizes.filter(n=>n>1000).length}, over 438: ${sizes.filter(n=>n>438).length}`);}
require("node:fs").writeFileSync(process.argv[3]??"/dev/null",order.map(path=>`${into.get(path)??0}\t${open.get(path)}\t${path}`).join("\n")+"\n");
