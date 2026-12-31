/** 🔎️ For files a walk reaches and the stored import graph does not: whether the graph holds them, who points at them there, and which modules of the tree import them by text. Reads only. usage: graph-importers.ts <name part>... */
const D=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";const inference=await import(D+"🕸️graph/📥️inference/🟨️.mjs") as any;await inference.libraryBootstrap;
const scripts=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs") as any,store=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs") as any;
const graph=await store.loadClosureGraphV1(scripts.closureGraphDirectoryV1(process.cwd())),trusted=await scripts.closureGraphWitnessedV1(graph),above=new Map<string,string[]>();
for(const r of graph.records() as any)for(const e of r.edges){const n=JSON.parse(e)[0];(above.get(n)??above.set(n,[]).get(n)!).push(r.key);}
const show=(k:string)=>{const r=graph.get(k);return(trusted.has(k)?"holds ":"stale ")+k.slice(-150)+" edges "+r.edges.length+" generated "+JSON.stringify(r.extra?.generated??null)?.slice(0,200);};
for(const part of process.argv.slice(2)){console.log("\n## "+part.slice(-90));const own=[...graph.records() as any].filter(r=>r.name.endsWith(part));for(const r of own)console.log(" node ",show(r.key));for(const k of new Set(own.flatMap(r=>above.get(r.name)??[])))console.log("  from",show(k));}
let g=0;for(const r of graph.records() as any)if(r.extra?.generated?.length)g++;console.log("nodes with generated outputs",g);process.exit(0);
