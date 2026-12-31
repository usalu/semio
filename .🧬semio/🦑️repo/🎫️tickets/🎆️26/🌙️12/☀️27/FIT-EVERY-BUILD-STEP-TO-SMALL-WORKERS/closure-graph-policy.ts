/** 🔣️ How many stored import nodes lean on the build policy file and on a TypeScript copy, in their own part or the shared one, and which of them are stale. Reads only. */
const D=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const inference=await import(D+"🕸️graph/📥️inference/🟨️.mjs") as any;await inference.libraryBootstrap;
const scripts=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs") as any,store=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs") as any;
const graph=await store.loadClosureGraphV1(scripts.closureGraphDirectoryV1(process.cwd())),trusted=await scripts.closureGraphWitnessedV1(graph),seen=new Map<any,string[]>(),n:Record<string,number>={};
const has=(l:any)=>{let r=seen.get(l);if(r===undefined){r=[];for(let i=0;i<l.paths.length;i++){const p=l.paths.at(i);if(p.endsWith("🏗️build/🔣️policy.json"))r.push("policy "+l.tuples.at(i).split(":").slice(0,2).map((x:string,k:number)=>k?new Date(+x).toISOString().slice(5,19):x).join(" "));else if(p.endsWith("typescript/lib/typescript.js"))r.push("typescript "+p.split("/").at(-5)!.slice(0,8));}seen.set(l,r);}return r;};
let all=0;for(const r of graph.records() as any){all++;const w=r.extra?.witness;if(!w)continue;for(const l of [w,w.base])if(l)for(const k of has(l)){const key=(trusted.has(r.key)?"holds ":"stale ")+(l===w?"own ":"shared ")+k;n[key]=(n[key]??0)+1;}}
console.log("nodes",all,"hold",trusted.size);for(const[k,v]of Object.entries(n).sort((a,b)=>b[1]-a[1]))console.log(v,k);process.exit(0);
