import{test}from"bun:test";
import{createIssuedResourceControlV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{captureCompilerBuildSourceInventoryV1}from"../../📥️source/🔏️closure/🏗️compiler/🟦️.ts";
import{repositoryCommandKernelV1}from"../🧭️selection/🟦️.ts";import{declareLibraryBuildTestEnvelopeV1}from"../../../🧪️testing/🪪️native-birth/🟦️.ts";declareLibraryBuildTestEnvelopeV1({suite:"build-command-line"});
import{withBuildTestInvocationV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import{existsSync,writeFileSync}from"node:fs";import{dirname,join,relative}from"node:path";
import pinned from"./🔣️pinned-graph-boundary.json";
test("probe",async()=>withBuildTestInvocationV1(async original=>{
 let d=import.meta.dir;while(!existsSync(join(d,"MODULE.bazel")))d=dirname(d);
 const entry=relative(d,repositoryCommandKernelV1(pinned.arguments,pinned.environment).entry);
 const inv=await captureCompilerBuildSourceInventoryV1(d,entry,original,createIssuedResourceControlV1(original,"probe",120000));
 const imp=new Map(inv.files.map(f=>[f.path,f.imports]));
 const target=inv.files.find(f=>f.path.endsWith("/🕸️graph/📥️load/🟦️.ts"))!.path;
 const edges=new Map(inv.files.map(f=>[f.path,Object.values(f.imports).map(v=>(Array.isArray(v)?v[1]:String(v)) as string)]));
 const prev=new Map<string,string>([[entry,""]]),queue=[entry];
 while(queue.length){const c=queue.shift()!;for(const n of edges.get(c)??[])if(!prev.has(n)){prev.set(n,c);queue.push(n);}}
 const parents:string[]=[];for(let c:string|undefined=target;c;c=prev.get(c)||undefined)parents.push(c);
 writeFileSync(process.env.PROBE_OUT!,JSON.stringify({entry,target,parents,hops:parents.map(p=>[p,imp.get(p)])},null,1));
}),150000);
