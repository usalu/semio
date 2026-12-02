import{mkdtempSync}from"node:fs";import{tmpdir}from"node:os";import{join}from"node:path";import{heapStats,heapSize}from"bun:jsc";
const B="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",W="/Users/ueli/Documents/semio",MiB=1048576;
const[N=1,STRIDE=40]=process.argv.slice(2);
const producer=await import(B+"🕸️graph/📥️inference/🟨️.mjs"),obs=await import(B+"👁️observation/🟨️.mjs");
const{openDeriverV1}=await import(B+"🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs");
const{readBuildOwnerRegistryV1}=await import(B+"🕸️graph/🚪️admission/🟦️.ts"),{ownerRegistryDigestV1}=await import(B+"🕸️graph/🧾️registry-reads/🟨️.mjs"),{loadedGraphAdmissionFormatV1}=await import(B+"🕸️graph/🔐️authority/🟦️.ts");
const{withBuildGraphStagingV1}=await import(B+"📥️inputs/💾️storage/🟨️.mjs");
const live=l=>{for(let i=0;i<4;i++){Bun.gc(true);}const s=heapStats(),u=process.memoryUsage();console.log(JSON.stringify({l,heap:+(s.heapSize/MiB).toFixed(0),extra:+(s.extraMemorySize/MiB).toFixed(0),objs:s.objectCount,rss:Math.round(u.rss/MiB)}));};
const registrySource=producer.readBuildOwnerRegistrySourceV1(W,"current"),registry=readBuildOwnerRegistryV1(JSON.parse(registrySource)),digest=ownerRegistryDigestV1(registry);
console.log("registry source bytes",registrySource.length,"owners",registry.owners.length);
await producer.libraryBootstrap;live("base");const classes=()=>{const s=Bun.generateHeapSnapshot(),by={};for(let i=0;i<s.nodes.length;i+=4){const c=s.nodeClassNames[s.nodes[i+2]],b=by[c]??={n:0,b:0};b.n++;b.b+=s.nodes[i+1];}return by;};const baseClasses=classes();
let derive=await openDeriverV1(W);live("open");
const all=registry.owners.filter((_,at)=>at%Number(STRIDE)===0).slice(Number(process.env.START??0),Number(process.env.START??0)+Number(N));
const staging=mkdtempSync(join(tmpdir(),"slice-stage-"));
let kept;
await withBuildGraphStagingV1({root:staging},async()=>{const c=await obs.captureObservedSourceInputsV1(async()=>{for(const owner of all){const a=await derive({path:JSON.stringify({format:loadedGraphAdmissionFormatV1,epoch:"h",registryDigest:digest,owner:owner.name,targets:["build","test"],inputs:[],selection:{kind:"all"}})});kept=a.fact.rows.length;live("after-derive "+owner.name+" rows "+kept);}return"d";},undefined,false);live("after-capture-outer rows "+c.observations.length);});
live("after-staging");
derive=undefined;live("deriver-dropped");
if(process.env.SNAP){
 const s=Bun.generateHeapSnapshot();console.log(Object.keys(s),s.nodes.length,s.edges.length,s.nodeClassNames?.length);
 const by={};for(let i=0;i<s.nodes.length;i+=4){const cls=s.nodeClassNames[s.nodes[i+2]];const b=by[cls]??={n:0,b:0};b.n++;b.b+=s.nodes[i+1];}
 console.log(JSON.stringify(Object.entries(by).sort((a,b)=>b[1].b-a[1].b).slice(0,24)));
}
{const{boundedCacheStatsV1}=await import(B+"🧊️bounded/🟨️.mjs");console.log(JSON.stringify(boundedCacheStatsV1().filter(s=>s.entries>0||s.bytes>0).map(s=>[s.name,s.entries,s.bytes,s.maxBytes])));
 const sa=await import(B+"🕸️graph/📥️inference/🧬️source-analyses/🟨️.mjs");console.log("rust cache",sa.RUST_SOURCE_CACHE.entries.size,sa.RUST_SOURCE_CACHE.bytes,sa.RUST_SOURCE_CACHE.limit);}
if(process.env.UNREACHED){
 const s=Bun.generateHeapSnapshot(),{nodes,edges,nodeClassNames,edgeNames,edgeTypes}=s,n=nodes.length/4,m=edges.length/4;
 const idx=new Map();for(let i=0;i<n;i++)idx.set(nodes[i*4],i);
 const from=new Int32Array(m),to=new Int32Array(m);const first=new Uint32Array(n+1);
 for(let e=0;e<m;e++){from[e]=idx.get(edges[e*4])??-1;to[e]=idx.get(edges[e*4+1])??-1;if(from[e]>=0&&to[e]>=0)first[from[e]+1]++;}
 for(let i=0;i<n;i++)first[i+1]+=first[i];
 const fill=first.slice(0,n),tg=new Uint32Array(first[n]),en=new Int32Array(first[n]);
 for(let e=0;e<m;e++){if(from[e]<0||to[e]<0)continue;const k=fill[from[e]]++;tg[k]=to[e];en[k]=e;}
 const seen=new Uint8Array(n),q=[0];seen[0]=1;for(let h=0;h<q.length;h++){const x=q[h];for(let k=first[x];k<first[x+1];k++){const t=tg[k];if(!seen[t]){seen[t]=1;q.push(t);}}}
 console.log("reached",q.length,"of",n);
 const hasIn=new Uint8Array(n);for(let x=0;x<n;x++)if(!seen[x])for(let k=first[x];k<first[x+1];k++)if(!seen[tg[k]])hasIn[tg[k]]=1;
 const roots={};let rootCount=0;
 for(let x=0;x<n;x++)if(!seen[x]&&!hasIn[x]){rootCount++;const c=nodeClassNames[nodes[x*4+2]];const r=roots[c]??={n:0,b:0};r.n++;r.b+=nodes[x*4+1];}
 console.log("unreached roots",rootCount,JSON.stringify(Object.entries(roots).sort((a,b)=>b[1].n-a[1].n).slice(0,15)));
 const un={};for(let x=0;x<n;x++)if(!seen[x]){const c=nodeClassNames[nodes[x*4+2]];const r=un[c]??={n:0,b:0};r.n++;r.b+=nodes[x*4+1];}
 console.log("unreached by class",JSON.stringify(Object.entries(un).sort((a,b)=>b[1].b-a[1].b).slice(0,10)));
}
if(process.env.SHRINK){const{shrinkBoundedCachesV1}=await import(B+"🧊️bounded/🟨️.mjs");console.log("freed",shrinkBoundedCachesV1(0));live("after-shrink-bounded");}
if(process.env.WM){
 const s=Bun.generateHeapSnapshot(),{nodes,edges,nodeClassNames,edgeNames,edgeTypes}=s,n=nodes.length/4,m=edges.length/4;
 const idx=new Map();for(let i=0;i<n;i++)idx.set(nodes[i*4],i);
 const wm=[];for(let i=0;i<n;i++)if(nodeClassNames[nodes[i*4+2]]==="WeakMap")wm.push([nodes[i*4+1],nodes[i*4]]);
 wm.sort((a,b)=>b[0]-a[0]);const top=new Map(wm.slice(0,12).map(([b,id])=>[id,b]));
 const out=[];for(let e=0;e<m;e++){const t=edges[e*4+1];if(top.has(t)){const f=idx.get(edges[e*4]);out.push([top.get(t),nodeClassNames[nodes[f*4+2]],edgeTypes[edges[e*4+2]],edgeNames[edges[e*4+3]]]);}}
 console.log("weakmaps",JSON.stringify(out));
}
await Bun.sleep(300);live("slept");
if(process.env.CLEARRET){const o=await import(B+"👁️observation/🟨️.mjs");console.log(Object.keys(o).filter(k=>/retain|clear|release|forget|reset|drop/i.test(k)).join(","));}
{const o=await import(B+"👁️observation/🟨️.mjs");console.log("sizes",JSON.stringify(o.inferenceCacheSizesV1()));
 console.log("collections",JSON.stringify(o.observationCollectionsV1().filter(c=>c.entries>0).sort((a,b)=>b.bytes-a.bytes).slice(0,25)));
 const r=await import(B+"🧠️memory/📋️slice-report/🟨️.mjs");console.log("report exports",Object.keys(r).join(","));
 o.releaseInferenceMemoryV1();await Bun.sleep(300);live("released-inference-memory");}

{const o=await import(B+"👁️observation/🟨️.mjs");
 const inputs=await import(B+"📥️inputs/🟨️.mjs");inputs.releaseInputMemoryV1();await Bun.sleep(300);live("released-input-memory");
 const reuse=await import(B+"🕸️graph/📥️inference/🧭️script-inputs/♨️reuse/🟨️.mjs");reuse.sharedSourceFilesV1.clear();await Bun.sleep(300);live("shared-source-files-cleared");
 const si=await import(B+"🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs");si.forgetRoundVerdictsV1();await Bun.sleep(300);live("round-verdicts-forgotten");}
{const si=await import(B+"🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs");si.resetClosureEntriesV1();await Bun.sleep(300);live("closure-entries-reset");
 const mem=await import(B+"🧠️memory/🟨️.mjs");mem.graphStringInternerV1.clear();await Bun.sleep(300);live("interner-cleared");
 const settle=await import(B+"🧠️memory/🧽️settle/🟨️.mjs");console.log(Object.keys(settle).join(","));
 try{const r=settle.reportRetainedGraphMemoryV1?.();console.log("report",JSON.stringify(r)?.slice(0,3000));}catch(e){console.log("report failed",String(e).slice(0,200));}
 await Bun.sleep(300);live("after-report");}

{const now=classes(),diff=Object.entries(now).map(([k,v])=>[k,v.n-(baseClasses[k]?.n??0),v.b-(baseClasses[k]?.b??0)]).sort((a,b)=>b[2]-a[2]).slice(0,14);console.log("class growth since base",JSON.stringify(diff));}
