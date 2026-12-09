/** 🌊 Contract: the edge discovery and the metadata producer give the same answer on the light index of the nodes as on the full nodes, and the streamed tail (nodes read from the spill, metadata folded in and released per owner) equals the eager tail exactly. */
import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{neutralBuildTargetV1}from"../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📜️contract/🟦️.ts";
import{openOwnerSpillV1}from"../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🪶️bounded/💾️owner-spill/🟨️.mjs";
import{assembleTailEagerV1,lightOwnerV1,streamTailV1,withMetadataV1}from"./tail.mjs";

const inference:any=await import("../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs");
await inference.libraryBootstrap;
const{cacheInternals}=inference;
const neutralize=(value:Record<string,any>,identity?:string)=>neutralBuildTargetV1(value,identity);
const seeded=(seed:number)=>()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
const canonical=(value:unknown):string=>JSON.stringify(value,(_,v)=>v&&typeof v==="object"&&!Array.isArray(v)?Object.fromEntries(Object.entries(v).sort(([a],[b])=>a<b?-1:a>b?1:0)):v);

const makeWorld=(seed:number,count:number)=>{
 const random=seeded(seed),names=Array.from({length:count},(_,at)=>"p"+at),roots:Record<string,string>={},files:Record<string,Record<string,string>>={};
 names.forEach((name,at)=>{roots[name]=at>2&&random()<0.25?roots[names[Math.floor(random()*at)]!]+"/"+name:"area"+(at%4)+"/"+name;files[name]={};});
 for(const name of names){
  const root=roots[name]!,dependencies:Record<string,string>={};
  for(let line=0;line<Math.floor(random()*3);line++)dependencies["@w/"+names[Math.floor(random()*count)]!]="1.0.0";
  files[name]![root+"/package.json"]=JSON.stringify({name:"@w/"+name,dependencies});
  for(let file=0;file<2+Math.floor(random()*3);file++){const lines:string[]=[];for(let line=0;line<1+Math.floor(random()*4);line++){const other=names[Math.floor(random()*count)]!,kind=random();lines.push(kind<0.5?`import x${line} from "../../${roots[other]}/file0.ts";`:kind<0.8?`import "@w/${other}/sub";`:`import z${line} from "node:path";`);}files[name]![root+"/file"+file+".ts"]=lines.join("\n")+"\nexport const v="+file+";\n";}
 }
 return{names,roots,files};
};
const fullNode=(name:string,root:string,random:()=>number)=>({name,root,projectType:"library",tags:["a","b"],implicitDependencies:["x"],...random()<0.4?{metadata:{nativeRoot:root,semio:{owner:name,extra:{deep:[1,2,3]}},other:{big:"z".repeat(50)}}}:{metadata:{other:{big:"z".repeat(50)}}},targets:Object.fromEntries(["build","test","lint"].map((target,at)=>[target,{executor:at?"repo:script":"repo:noop",options:{command:`run ${name} ${target}`},inputs:["{projectRoot}/**"],outputs:[`dist/${name}`],cache:true}]))});
const materialize=(world:ReturnType<typeof makeWorld>)=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"tail-")));for(const entries of Object.values(world.files))for(const[path,text]of Object.entries(entries)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}return root;};
const pairs=(edges:any[])=>edges.map(edge=>JSON.stringify(edge)).sort();

for(const seed of[0,1,2,3,4])test(`seeded world ${seed} of 5: edges, metadata and the streamed tail on the light index equal the full nodes`,async()=>{
 const world=makeWorld(26112026+seed,8+seed*10),root=materialize(world),random=seeded(seed+7),directory=mkdtempSync(join(tmpdir(),"tail-spill-")),spill=openOwnerSpillV1({file:join(directory,"p.bin")});
 try{
  const nodes=Object.fromEntries(world.names.map(name=>[name,fullNode(name,world.roots[name]!,random)])),light=Object.fromEntries(Object.entries(nodes).map(([name,node])=>[name,lightOwnerV1(node)])),projectFileMap=Object.fromEntries(world.names.map(name=>[name,Object.keys(world.files[name]!).map(file=>({file}))]));
  const contextOf=(projects:Record<string,any>)=>({workspaceRoot:root,projects,fileMap:{projectFileMap},selection:{kind:"all"},completeSourceImports:false,moduleGraphProjects:new Set(world.names)});
  const fullContext=contextOf(nodes),fullEdges=await cacheInternals.createDependenciesImplementation({},fullContext),fullMetadata=cacheInternals.createMetadataImplementation({nodes:Object.fromEntries(Object.entries(nodes).map(([name,data])=>[name,{name,type:"lib",data}]))},{},fullContext);
  const lightContext=contextOf(light),lightEdges=await cacheInternals.createDependenciesImplementation({},lightContext),lightMetadata=cacheInternals.createMetadataImplementation({nodes:Object.fromEntries(Object.entries(light).map(([name,data])=>[name,{name,type:"lib",data}]))},{},lightContext);
  expect(pairs(lightEdges),"edges").toEqual(pairs(fullEdges));expect(fullEdges.length).toBeGreaterThan(0);
  expect(canonical(lightMetadata),"metadata").toBe(canonical(fullMetadata));
  for(const name of world.names)spill.spill(name,nodes[name]);
  const eagerProjects=Object.fromEntries(world.names.map(name=>[name,structuredClone(nodes[name])])),eager=assembleTailEagerV1(eagerProjects,structuredClone(lightMetadata),neutralize);
  const metadata=structuredClone(lightMetadata),streamed:[string,unknown][]=[];
  for await(const batch of streamTailV1({names:world.names,read:name=>spill.take(name),metadata,neutralize,estimate:node=>JSON.stringify(node).length,budgetBytes:600}))streamed.push(...batch);
  expect(streamed.map(([name])=>name)).toEqual(Object.keys(eager));
  expect(canonical(Object.fromEntries(streamed))).toBe(canonical(eager));
  expect(Object.keys(metadata),"every metadata clone was released as the stream passed its owner").toEqual([]);
 }finally{spill.close({remove:true});rmSync(directory,{recursive:true,force:true});rmSync(root,{recursive:true,force:true});}
});

test("the metadata value is validated as in the eager tail and the metadata of an owner without a node is ignored",async()=>{
 expect(()=>withMetadataV1({name:"a"},{})).toThrow("Project metadata DATA object required");
 expect(()=>withMetadataV1({name:"a"},{metadata:[]})).toThrow("Project metadata DATA object required");
 expect(withMetadataV1({name:"a",metadata:{x:1,semio:{a:1}}},{metadata:{y:2,semio:{b:2}}})).toEqual({name:"a",metadata:{x:1,y:2,semio:{a:1,b:2}}});
 const directory=mkdtempSync(join(tmpdir(),"tail-spill-")),spill=openOwnerSpillV1({file:join(directory,"p.bin")});
 try{
  spill.spill("a",{name:"a",root:"a",targets:{}});const metadata:Record<string,any>={a:{metadata:{m:1}},ghost:{metadata:{m:2}}},out:string[]=[];
  for await(const batch of streamTailV1({names:["a"],read:name=>spill.take(name),metadata,neutralize,estimate:()=>1,budgetBytes:10}))out.push(...batch.map(([name])=>name));
  expect(out).toEqual(["a"]);expect(metadata).toEqual({});
 }finally{spill.close({remove:true});rmSync(directory,{recursive:true,force:true});}
});

import{lazyOwnerEntriesV1}from"./owners.mjs";
import{heapStats}from"bun:jsc";
test("lazy owner entries behave as the eager list for every access pattern of the consumers and keep the nodes out of the heap",async()=>{
 const count=400,names=Array.from({length:count},(_,at)=>"q"+at),directory=mkdtempSync(join(tmpdir(),"tail-spill-")),spill=openOwnerSpillV1({file:join(directory,"p.bin")});
 const random=seeded(3);
 try{
  for(const name of names)spill.spill(name,{...fullNode(name,"area/"+name,random),targets:Object.fromEntries(Array.from({length:6},(_,t)=>[`t${t}`,{executor:"repo:script",options:{command:"x".repeat(1500)},inputs:Array.from({length:30},(_,i)=>"in/"+i+"y".repeat(60))}]))});
  const entryOf=(name:string,node:any)=>({name,root:node.root,...node.metadata?.nativeRoot?{nativeRoot:node.metadata.nativeRoot}:{},config:"c/"+name,...name.endsWith("3")?{tag:"tests"}:{},node,nodeRows:[name]});
  const stream=()=>streamTailV1({names,read:name=>spill.take(name),metadata:{},neutralize,estimate:node=>JSON.stringify(node).length,budgetBytes:20000});
  const eager:any[]=[];for await(const batch of stream())for(const[name,node]of batch)eager.push(entryOf(name,node));
  const settle=()=>{for(let at=0;at<3;at++)Bun.gc(true);return heapStats().heapSize;};
  const eagerBytes=(()=>{const before=settle();const keep=eager;const after=settle();return after-before+JSON.stringify(keep).length;})();
  const before=settle(),lazy:any=await lazyOwnerEntriesV1({batches:stream(),entryOf}),resident=settle()-before;
  try{
   expect(lazy.length).toBe(eager.length);
   expect(canonical(lazy.map((owner:any)=>owner)),"spread/JSON").toBe(canonical(eager));
   expect(new Map(lazy.map((owner:any)=>[owner.name,owner])).size).toBe(count);
   expect(lazy.filter((owner:any)=>owner.tag===undefined).map((owner:any)=>owner.name)).toEqual(eager.filter(owner=>owner.tag===undefined).map(owner=>owner.name));
   expect(Object.keys(lazy[5].node.targets)).toEqual(Object.keys(eager[5].node.targets));
   expect({...lazy[7]}.node).toEqual(eager[7].node);
   console.log(JSON.stringify({entries:count,eagerMegabytes:+(eagerBytes/1048576).toFixed(1),lazyResidentMegabytes:+(Math.max(0,resident)/1048576).toFixed(2)}));
   expect(Math.max(0,resident)).toBeLessThan(eagerBytes/5);
  }finally{lazy.close();}
 }finally{spill.close({remove:true});rmSync(directory,{recursive:true,force:true});}
});

import{shapedOwnerEagerV1,shapedOwnerLazyV1}from"./shape.mjs";
test("shaped owners from lazy entries parse each node once (the eager construction parses it twice), equal the eager owners, and the stored body reads the node once per owner in batches without retaining it",async()=>{
 const count=300,names=Array.from({length:count},(_,at)=>"s"+at),directory=mkdtempSync(join(tmpdir(),"tail-spill-")),spill=openOwnerSpillV1({file:join(directory,"p.bin")}),random=seeded(11);
 try{
  for(const name of names)spill.spill(name,{...fullNode(name,"area/"+name,random),targets:Object.fromEntries(Array.from({length:6},(_,t)=>[`t${t}`,{executor:"repo:script",options:{command:"x".repeat(1500)},inputs:Array.from({length:30},(_,i)=>"in/"+i+"y".repeat(60))}]))});
  const entryOf=(name:string,node:any)=>({name,root:node.root,...node.metadata?.nativeRoot?{nativeRoot:node.metadata.nativeRoot}:{},config:"c/"+name,...name.endsWith("3")?{tag:"tests"}:{},node,nodeRows:[name]});
  const stream=()=>streamTailV1({names,read:name=>spill.take(name),metadata:{},neutralize,estimate:node=>JSON.stringify(node).length,budgetBytes:20000});
  const parses=new Map<string,number>(),onParse=(name:string)=>parses.set(name,(parses.get(name)??0)+1);
  const part=await lazyOwnerEntriesV1({batches:stream(),entryOf,onParse}),edges=[{source:"x",target:"y"}];
  try{
   const eagerEntries:any[]=[];for await(const batch of stream())for(const[name,node]of batch)eagerEntries.push(entryOf(name,node));
   const lazyEagerShape=part.map((owner:any)=>shapedOwnerEagerV1(owner,edges));
   expect([...parses.values()].every(count=>count===2),"the eager construction parses every node twice (node, then its targets) and holds it").toBe(true);
   parses.clear();
   const shaped=part.map((owner:any)=>shapedOwnerLazyV1(owner,edges));
   expect(parses.size,"shaping reads no node at all").toBe(0);
   const eagerShaped=eagerEntries.map(owner=>shapedOwnerEagerV1(owner,edges));
   expect(Object.keys(shaped[0])).toEqual(Object.keys(eagerShaped[0]));
   const bodyOf=(owner:any)=>({version:1,name:owner.name,root:owner.root,kind:owner.kind,node:owner.node,edges:owner.edges,targets:owner.targets,...(owner.config?{config:owner.config}:{}),...(owner.nativeRoot?{nativeRoot:owner.nativeRoot}:{})});
   const settle=()=>{for(let at=0;at<3;at++)Bun.gc(true);return heapStats().heapSize;};
   const base=settle();let peak=0,stored=0;const written:string[]=[];
   for(let from=0;from<shaped.length;from+=16){
    for(const owner of shaped.slice(from,from+16)){written.push(createHash("sha256").update(canonical(bodyOf(owner))).digest("hex"));stored++;}
    peak=Math.max(peak,settle()-base);
   }
   expect(stored).toBe(count);expect(written).toEqual(eagerShaped.map(owner=>createHash("sha256").update(canonical(bodyOf(owner))).digest("hex")));
   expect([...parses.values()].every(count=>count===1)&&parses.size===count,"one parse per owner for the stored body").toBe(true);
   console.log(JSON.stringify({retainedAfterStoreMegabytes:+(Math.max(0,peak)/1048576).toFixed(2)}));
   expect(Math.max(0,peak)).toBeLessThan(2*1048576);
  }finally{part.close();}
 }finally{spill.close({remove:true});rmSync(directory,{recursive:true,force:true});}
});
