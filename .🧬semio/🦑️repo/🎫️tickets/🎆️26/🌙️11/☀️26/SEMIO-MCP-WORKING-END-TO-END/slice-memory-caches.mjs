import{mkdtempSync}from"node:fs";import{tmpdir}from"node:os";import{join}from"node:path";import{heapStats}from"bun:jsc";
const B="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",W="/Users/ueli/Documents/semio",MiB=1048576;
const[START=0,N=1,STRIDE=40]=process.argv.slice(2);
const producer=await import(B+"🕸️graph/📥️inference/🟨️.mjs"),obs=await import(B+"👁️observation/🟨️.mjs");
const{readBuildOwnerRegistryV1}=await import(B+"🕸️graph/🚪️admission/🟦️.ts"),{withBuildGraphStagingV1}=await import(B+"📥️inputs/💾️storage/🟨️.mjs");
const live=async l=>{await Bun.sleep(300);for(let i=0;i<4;i++)Bun.gc(true);const s=heapStats();const r={l,mb:+((s.heapSize+s.extraMemorySize)/MiB).toFixed(0),objs:s.objectCount};console.log(JSON.stringify(r));return r;};
const registry=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(W,"current")));
await producer.libraryBootstrap;await live("base");
const all=registry.owners.filter((_,at)=>at%Number(STRIDE)===0).slice(Number(START),Number(START)+Number(N));
const native=new Map(),closures=new Map(),staging=mkdtempSync(join(tmpdir(),"slice-stage-"));
const sizes=()=>{const o={};for(const [n,m] of [["native",native],["closures",closures]]){let items=0;for(const v of m.values())items+=v instanceof Map||v instanceof Set?v.size:Array.isArray(v)?v.length:1;o[n]={keys:m.size,items};}return o;};
await withBuildGraphStagingV1({root:staging},async()=>{await obs.captureObservedSourceInputsV1(async()=>{for(const owner of all){const{value,observations}=await obs.withObservationRoundV1(()=>obs.captureObservedSourceInputsV1(()=>producer.discoverBuildOwnerAdmissionFactsV1(owner,["build","test"],registry,{workspaceRoot:W,selection:{kind:"all"},nativeCache:native,nativeClosures:closures,preparationControl:{advance:async()=>{}}},[]),undefined,false));console.log(owner.name,"rows",observations.length,JSON.stringify(sizes()));}return"d";},undefined,false);});
await live("after-owners");
native.clear();closures.clear();await live("caches-cleared");
obs.releaseInferenceMemoryV1();await live("released");
if(process.env.TOP){
 const s=Bun.generateHeapSnapshot(),{nodes,edges,nodeClassNames,edgeNames,edgeTypes}=s,n=nodes.length/4,m=edges.length/4;
 const idx=new Map();for(let i=0;i<n;i++)idx.set(nodes[i*4],i);
 const inEdges=new Map();for(let e=0;e<m;e++){const t=edges[e*4+1];let l=inEdges.get(t);if(!l)inEdges.set(t,l=[]);if(l.length<4)l.push(e);}
 const label=e=>{const f=idx.get(edges[e*4]);return nodeClassNames[nodes[f*4+2]]+"."+edgeNames[edges[e*4+3]];};
 const chain=(id,depth)=>{const l=inEdges.get(id)??[];if(!l.length||depth===0)return"<root>";const named=l.find(e=>edgeTypes[edges[e*4+2]]!=="Internal")??l[0];return label(named)+" < "+chain(edges[named*4],depth-1);};
 const order=Array.from({length:n},(_,i)=>i).filter(i=>nodeClassNames[nodes[i*4+2]]==="Cell Butterfly").sort((a,b)=>nodes[b*4+1]-nodes[a*4+1]).slice(0,30);
 for(const i of order){console.log(nodes[i*4+1],chain(nodes[i*4],5));}
}
