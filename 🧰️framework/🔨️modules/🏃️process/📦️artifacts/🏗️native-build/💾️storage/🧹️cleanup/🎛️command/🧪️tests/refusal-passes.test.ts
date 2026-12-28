/** 🛑️ Contract: the refusal of a guarded mover passes through the inspection of a persistent receiver, which never goes on as if the receiver were gone; every mover is told the lease the inspection holds.
 * @see ../🟦️.ts
 * @see ./🛡️refusal.json */
import{expect,test}from"bun:test";
import{join}from"node:path";
import{loadProductFunctionsV1}from"../../../../../../🧪️testing/🧩️extracted-function/🟦️.ts";
import corpus from"./🛡️refusal.json";

test("a refusal of a mover passes on and the receiver is never absent",async()=>{
 const directory="/w/.cache/b/r";
 for(const row of corpus.cases){
  const refusal=Error("content stays"),told:unknown[]=[],refuse=(...values:unknown[])=>{told.push(values.at(-1));throw refusal;};
  const bindings={join,Error,checkResourceLeaseControl:()=>{},readNativeBootSessionV1:async()=>{},healNativeProcessBootV1:async()=>{},exact:()=>{},nativeRecomputableRetirementPendingV1:()=>false,existsSync:(path:string)=>path===directory,nativePartitionPublicationPendingV1:()=>false,requireNativeImagePublicationSettledV1:()=>{},nativeImageRootV1:(path:string)=>join(path,"m"),healNativeTornReceiverV1:async()=>row.site==="torn"?"retire":"intact",retireNativeTornReceiverV1:refuse,removeEmptyNativeReceiverShellV1:refuse};
  const inspect=(await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["inspectPersistentReceiver"],bindings)).inspectPersistentReceiver;
  const receiver={options:{directory,leaseDirectory:"/w/.cache/b/c"},parents:[],stage:"writer"};
  await expect(inspect(receiver,{}),row.name).rejects.toBe(refusal);
  expect(told,row.name).toEqual(["native-fixed-image:"+directory]);
 }
});
