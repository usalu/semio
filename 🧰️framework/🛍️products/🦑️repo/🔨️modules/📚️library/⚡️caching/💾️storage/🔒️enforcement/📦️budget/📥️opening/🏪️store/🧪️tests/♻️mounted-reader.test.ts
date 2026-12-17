import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";

function extract(path:string,name:string){
 const source=ts.createSourceFile(path,readFileSync(new URL(path,import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);
 if(!owner)throw Error("Actual repository recovered owner missing");
 return ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return "+name,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
}

test("recovered mounted child stays inside the issued repository reader and partition", async()=>{
 const invocation={},requested={},enrolled={},issued={},original={},partition={},child={},frame={};
 const store={invocation,control:{},image:original};
 const scope={store,kind:"reader",partition:true};
 const partitionOwner=new Function(
  "withRepositoryPartitionOperationV1","withNativePlatformRecoveredMountedChildV1",
  extract("../../🟦️.ts","withRepositoryCachePartitionRecoveredMountedChildV1"),
 )(
  (image:unknown,control:unknown,body:(parent:object,actual:object)=>Promise<unknown>)=>{
   expect([image,control]).toEqual([original,enrolled]);return body(partition,issued);
  },
  (parent:unknown,input:{directory:string;control:object},body:(child:object,actual:object)=>Promise<unknown>)=>{
   expect([parent,input.directory,input.control]).toEqual([partition,"/issued/sibling",issued]);return body(child,issued);
  },
 );
 const ports={
  issuedStores:new Map([[store,scope]]),requireOwner:()=>{},
  requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},
  consumerFrames:{getStore:()=>frame},retainedFrame:()=>true,
  enrollConsumer:(ownerFrame:object,control:object,body:(actual:object)=>unknown)=>{
   expect([ownerFrame,control]).toEqual([frame,requested]);return body(enrolled);
  },
  withRepositoryCachePartitionRecoveredMountedChildV1:partitionOwner,
 };
 const enter=new Function(...Object.keys(ports),extract("../🟦️.ts","withRepositoryCacheStoreRecoveredMountedChildV1"))(...Object.values(ports));
 expect(()=>enter({}, {directory:"/issued/sibling",control:requested}, async()=>{})).toThrow("Exact issued cache recovered mounted child owner required");
 const result=await enter(store,{directory:"/issued/sibling",control:requested},async(image:object,actual:object)=>{
  expect([image,actual]).toEqual([child,issued]);return "done";
 });
 expect(result).toBe("done");
});
