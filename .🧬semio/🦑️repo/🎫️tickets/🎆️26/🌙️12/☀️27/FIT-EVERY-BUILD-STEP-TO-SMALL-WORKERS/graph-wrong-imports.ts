/** 🧮️ Counts the valid module nodes of the stored import graph whose file names a relative import (static, not type-only) that no edge of the node carries and that exists as a file: the node was noted from an older text of the file. Reads only. Run from the checkout root. */
import{readFileSync,existsSync,statSync}from"node:fs";import{join,dirname,resolve}from"node:path";
const R=process.cwd(),D=R+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",inference=await import(D+"🕸️graph/📥️inference/🟨️.mjs") as any;await inference.libraryBootstrap;
const scripts=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs") as any,store=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs") as any;
const graph=await store.loadClosureGraphV1(scripts.closureGraphDirectoryV1(R)),trusted=await scripts.closureGraphWitnessedV1(graph);let n=0,plain=0;const wrong=new Map<string,string[]>();
for(const r of graph.records() as any){if(r.kind!=="module"||!trusted.has(r.key)||JSON.parse(r.key)[4]!==null)continue;const p=join(R,r.name.slice(16));let text;try{text=readFileSync(p,"utf8");}catch{continue;}n++;
 const edges=new Set(r.edges.map((e:string)=>JSON.parse(e)[0].slice(16)));
 for(const m of text.matchAll(/^\s*import\s+(?!type\b)(?:[^"'`;]*?\sfrom\s*)?"(\.{1,2}\/[^"]+)"/gmu)){const f=resolve(dirname(p),m[1]!);if(!existsSync(f)||!statSync(f).isFile())continue;const name=f.slice(R.length+1);if(!edges.has(name))(wrong.get(r.name)??wrong.set(r.name,[]).get(r.name)!).push(m[1]!);else plain++;}}
console.log("valid module nodes",n,"imports found as edges",plain,"modules with a missing import",wrong.size);
for(const[k,v]of wrong){const s=statSync(join(R,k.slice(16)));console.log(new Date(s.mtimeMs).toLocaleString("sv"),"ctime",new Date(s.ctimeMs).toLocaleString("sv"),k.slice(-90),[...new Set(v)].slice(0,3));}process.exit(0);
