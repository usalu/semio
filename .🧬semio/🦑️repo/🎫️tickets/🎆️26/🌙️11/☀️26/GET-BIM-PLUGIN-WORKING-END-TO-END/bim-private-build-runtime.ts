import assert from "node:assert/strict";
import { lstat,readlink,realpath } from "node:fs/promises";
import { isAbsolute,relative,sep } from "node:path";
import { verifyCheckoutProjectionV1,type CheckoutSnapshotBindingV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { checkResourceLeaseControl } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { inspectMaterializationSourcesV1,selectMaterializationSourcesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/📦️materialize/🟦️.ts";
import { readBimSourceDependencyLinksV1 } from "./bim-build-dependency-scope.ts";
import type { BimIssuedPlanV1 } from "./bim-candidate-planned-runtime.ts";

type View=Pick<BimIssuedPlanV1,"workspace"|"source"|"digest"|"signal"|"bindings">;

/** 🔍 Compares the kept private working copy to the sealed cut and its exact issued dependency links. */
export async function assertBimPrivateBuildViewV1(issued:View,outputs:readonly string[]){
  const {workspace,source,digest,bindings,signal}=issued,projection:CheckoutSnapshotBindingV1[]=[],present=new Set<string>();
  for(const [path,target] of bindings){
    signal.throwIfAborted();
    const relativePath=relative(workspace,path),name=relativePath.split(sep).join("/");
    assert.ok(!isAbsolute(relativePath)&&!name.split("/").some(part=>!part||part===".."||part===".")&&name.split("/").at(-1)==="node_modules"&&
      (await lstat(path)).isSymbolicLink()&&await realpath(path)===target,"Installed candidate binding differs from the issued provider");
    present.add(name);projection.push({kind:"link",path:name,target:await readlink(path)});
  }
  assert.ok(present.size,"No issued private build dependencies");
  for(const path of await readBimSourceDependencyLinksV1(source,()=>signal.throwIfAborted())){
    if(!present.has(path))projection.push({kind:"removed",path});
  }
  const proof=await verifyCheckoutProjectionV1(source,workspace,{signal,outputFiles:outputs,bindingProjection:projection});
  assert.ok(proof.ok&&proof.digest===digest&&!proof.extra.length,"Kept private build workspace differs from its authenticated candidate");
}

/** 📦 Holds the original provider generations and observes their complete content around native raw export. */
export async function withBimPrivateBuildRuntimeV1<T>(issued:BimIssuedPlanV1,outputs:readonly string[],body:(view:Readonly<{sourceRoot:string;root:string;verify:()=>Promise<void>}>)=>Promise<T>){
  let active=true;
  const checkpoint=()=>{
    assert.ok(active,"BIM build runtime scope has closed");
    checkResourceLeaseControl(issued.control);
  };
  const selected=await selectMaterializationSourcesV1(issued.bindings,issued.workspace,issued.source,issued.providers,checkpoint);
  const observe=async()=>(await inspectMaterializationSourcesV1(selected,checkpoint)).map(({root,generation,digest,entries,bytes,files})=>({root,generation,digest,entries,bytes,files}));
  const content=await observe();
  assert.ok(content.length,"Exact release dependency generation content required");
  const verify=async()=>{
    checkpoint();
    await issued.recheckPlanned();
    await assertBimPrivateBuildViewV1(issued,outputs);
    assert.deepEqual(await observe(),content,"BIM build runtime dependency content changed");
    checkpoint();
  };
  try{
    await assertBimPrivateBuildViewV1(issued,outputs);
    const result=await body({sourceRoot:issued.source,root:issued.workspace,verify});
    await verify();
    return result;
  }finally{active=false;}
}
