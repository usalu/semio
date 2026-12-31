/** 🌳️ Counts how many stored nodes of this machine's import graph still hold, and whether the others fail by themselves or by the layer many nodes share. Reads only. Run from the checkout root. */
const D=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",began=performance.now(),at=()=>Math.round((performance.now()-began)/100)/10+" s";
const inference=await import(D+"🕸️graph/📥️inference/🟨️.mjs") as any;await inference.libraryBootstrap;
const scripts=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs") as any,store=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs") as any,watch=await import(D+"👁️observation/🟨️.mjs") as any;
const directory=scripts.closureGraphDirectoryV1(process.cwd()),graph=await store.loadClosureGraphV1(directory);console.log("loaded",at());
const records=[...graph.records()],memos={tuples:new Map(),verdicts:new Map()},trusted=await scripts.closureGraphWitnessedV1(graph);console.log("nodes",records.length,"hold",trusted.size,"without witness",records.filter((r:any)=>!r.extra?.witness).length,at());
const bases=new Map<any,{nodes:number;failing:number}>();
for(const r of records as any[]){const w=r.extra?.witness;if(!w?.base)continue;const row=bases.get(w.base)??{nodes:0,failing:0};row.nodes++;if(!trusted.has(r.key))row.failing++;bases.set(w.base,row);}
console.log("shared layers",bases.size);
for(const[base,row]of[...bases].sort((a,b)=>b[1].nodes-a[1].nodes).slice(0,8))console.log("  layer of",row.nodes,"nodes,",row.failing,"fail; layer itself holds:",await watch.observationWitnessHoldsV1(base,memos),"rows",Object.fromEntries(Object.entries(base).map(([k,v]:any)=>[k,Array.isArray(v)?v.length:typeof v])));
const alone=(records as any[]).filter(r=>r.extra?.witness&&!trusted.has(r.key)),own=[];for(const r of alone.slice(0,4000)){const{base,...rest}=r.extra.witness;if(!await watch.observationWitnessHoldsV1(rest,memos))own.push(r.name);}
console.log("failing",alone.length,"of the first",Math.min(4000,alone.length),"fail without the layer too:",own.length,at());for(const n of own.slice(0,8))console.log("   ",n.slice(-110));
process.exit(0);
