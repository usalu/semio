import {test,expect} from "bun:test";
import {spawn} from "node:child_process";
import {existsSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {capturedLoaderArgumentsV1} from "../../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import {acquirePartitionGroupV1,partitionGroupV1,partitionUsableV1,readPartitionPinV1,releasePartitionPinV1} from "../../🔀️partition/📌️retention/🟦️.ts";
import {readSealedLoaderV1,readSealedPointerV1,readSealedSnapshotV1,sealedEntryOfV1} from "../../🟦️.ts";
import {resolveSealedImplementationV1} from "../../📤️promotion/🟦️.ts";
import {fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1} from "../🧫️fixtures/🟦️.ts";

const kernelEntry="tool/kernel.ts";
test("a pinned waiter survives several promotions with changing loaders and the collection after each, then starts and runs",async()=>{
 const policy={...testPolicyV1,keepPrevious:1,quietMilliseconds:0,maximumBytes:1},root=makeFixtureWorkspaceV1("A");
 try{
  writeFileSync(join(root,kernelEntry),readFileSync(join(root,fixtureEntryV1),"utf8"));
  const promote=async(entry:string,round:number)=>{const store=sealedEntryOfV1(root,entry,policy);await resolveSealedImplementationV1(root,store,{capture:fixtureCaptureV1(root,entry,undefined,join(root,".memo-"+entry.replaceAll("/","-")+".json")),loader:fixtureLoaderV1+"\n//"+round,load:async()=>({ok:true as const,milliseconds:1}),policy,environment:{SEMIO_LANGUAGE:undefined,LC_ALL:undefined,LANG:undefined},write:()=>{}});return readSealedPointerV1(store)!;};
  const door=await promote(fixtureEntryV1,0),kernel=await promote(kernelEntry,0),group=partitionGroupV1(door,[kernel]),pinned=acquirePartitionGroupV1(root,fixtureEntryV1,[kernelEntry],group,policy);
  expect(pinned.committed).toBe(true);
  for(const [round,label] of [[1,"B"],[2,"C"],[3,"R"],[4,"A"]] as const){
   setFixtureTreeV1(root,label);await promote(fixtureEntryV1,round);await promote(kernelEntry,round);
   const held=readPartitionPinV1(root,pinned.token,policy)!;
   expect(partitionUsableV1(root,held,policy),"round "+round).toBe(true);
   for(const pointer of [held.door,...held.kernels]){const store=sealedEntryOfV1(root,pointer.entry,policy);expect(readSealedSnapshotV1(store,pointer),"snapshot "+round).toBeDefined();expect(readSealedLoaderV1(store,pointer),"loader "+round).toBeDefined();}
  }
  const held=readPartitionPinV1(root,pinned.token,policy)!,store=sealedEntryOfV1(root,kernelEntry,policy),pointer=held.kernels[0]!,text=readSealedSnapshotV1(store,pointer)!,loader=readSealedLoaderV1(store,pointer)!;
  const out=await new Promise<string>(accept=>{const child=spawn(process.execPath,capturedLoaderArgumentsV1(loader,[pointer.digest,"x","y"]),{stdio:["ignore","pipe","pipe","pipe"],env:{...process.env,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});let output="";child.stdout!.on("data",data=>output+=data);child.stderr!.on("data",data=>output+=data);child.on("close",()=>accept(output));(child.stdio[3] as NodeJS.WritableStream).end(text);});
  expect(out).toContain("x");
  releasePartitionPinV1(root,pinned.token,policy);
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);

import {relative as relativeV1} from "node:path";
import {fileURLToPath as fileURLToPathV1} from "node:url";
import {readFileSync as readFileV1} from "node:fs";
import ts from "typescript";
import {repositoryCommandKernelV1} from "../../../⌨️command/🧭️selection/🟦️.ts";
import kernelSchema from "../../../⌨️command/🧭️selection/🧬️schema/🔣️.json" with {type:"json"};
test("a command born in a source snapshot names its kernel against the original checkout, the root of the pinned entries",()=>{
 const original=fileURLToPathV1(new URL("../../../../../../../../../../",import.meta.url)).replace(/\/$/u,""),snapshot=join(original,".cache/f/snapshots/run-1/root"),kernel=repositoryCommandKernelV1(["cargo","--","metadata"],{}),pinned=Object.values(kernelSchema.properties.kernels.const).map(path=>relativeV1(original,fileURLToPathV1(new URL("../../../⌨️command/"+path,import.meta.url))).split("\\").join("/"));
 expect(pinned).toContain(relativeV1(original,kernel.entry).split("\\").join("/"));
 expect(pinned).not.toContain(relativeV1(snapshot,kernel.entry).split("\\").join("/"));
 const source=readFileV1(new URL("../../../⌨️command/🏃️invocation/🟦️.ts",import.meta.url),"utf8");
 expect(source).toContain("executeImplementationV1(sealedRoot,repositoryCommandKernelKeyV1(kernel.entry)");
 expect(source).toContain("repositoryRoot:root,");expect(source.match(/sealedRoot/gu)?.length).toBe(3);expect(source).toContain("waitForHealthyTreeV1({root,");expect(source).toContain("snapshotEditHealthScopeV1({root,");
 const file=fileURLToPathV1(new URL("../../../📜️script.ts",import.meta.url)),tree=ts.createSourceFile(file,readFileV1(file,"utf8"),ts.ScriptTarget.Latest,true),roots:Record<string,string[]>={};
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&["runOwnedBuildInvocationV1","repositoryCargoPreparationStorageV1"].includes(node.expression.text)){const position=node.expression.text==="runOwnedBuildInvocationV1"?6:0;(roots[node.expression.text]??=[]).push(node.arguments[position]?.getText(tree)??"absent");}ts.forEachChild(node,visit);};
 visit(tree);
 expect(roots).toEqual({runOwnedBuildInvocationV1:["this.originalRoot"],repositoryCargoPreparationStorageV1:["this.originalRoot"]});
});
