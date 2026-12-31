/** 🔬️ For named modules of the stored import graph: whether the graph holds them as valid, when they were noted against when the file changed, and every fact of their witness beside today's. Reads only. usage, from the checkout root: graph-node-truth.ts <end of a module path>... */
import{statSync}from"node:fs";import{join}from"node:path";
const D=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",inference=await import(D+"🕸️graph/📥️inference/🟨️.mjs") as any;await inference.libraryBootstrap;
const scripts=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs") as any,store=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs") as any;
const graph=await store.loadClosureGraphV1(scripts.closureGraphDirectoryV1(process.cwd())),trusted=await scripts.closureGraphWitnessedV1(graph);
const today=(p:string)=>{try{const s=statSync(p);return[s.size,s.mtimeMs,s.ctimeMs,s.ino,s.mode].join(":");}catch(e:any){return"!"+e?.code;}};
for(const end of process.argv.slice(2))for(const r of graph.records() as any)if(r.name.endsWith(end)){const w=r.extra?.witness,own=join(process.cwd(),r.name.replace("{workspaceRoot}/",""));console.log("\n"+(trusted.has(r.key)?"VALID ":"stale ")+r.key.slice(-120)+" edges "+r.edges.length+" witness "+(w?Object.keys(w).join(","):"none"));
 for(const[label,layer]of[["own",w],["shared",w?.base]] as const){if(!layer)continue;let same=0,seen=false;for(let i=0;i<layer.paths.length;i++){const p=layer.paths.at(i),was=layer.tuples.at(i),now=today(p);if(p===own)seen=true;if(was===now)same++;else console.log("  "+label+" differs "+p.replace(process.cwd(),"").slice(-90)+" was "+was+" now "+now);}console.log("  "+label+" paths "+layer.paths.length+" same "+same+" holds its own file "+seen+" typed "+layer.typed?.length+" code "+layer.code?.length+" live "+JSON.stringify(layer.live)?.slice(0,160));}
 for(const e of r.edges)console.log("   edge "+JSON.parse(e)[0].slice(-90));}
process.exit(0);
