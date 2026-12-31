import {currentToolReceiptV1,locateToolV1,rememberToolV1,resolvePinV1,toolRowsV1,type ToolContextV1,type ToolRowV1,type ToolSetupReceiptsV1} from "../../../🧰️tool-setup/🟦️.ts";

/** 🧾️ What a machine remembers of the managed tools it checked: whether the last good check still holds for a tool, and that a check just ended well. */
export type KeptToolsV1=Readonly<{current:(id:string)=>boolean;remember:(id:string)=>void}>;

/** 🧾️ Reads and leaves the receipts the tool setup keeps, so a test file asks for a tool only when its file, its place or its pin changed or a day passed: on 30 December 2026 the question took 0.3 s of work and waited 47 s for the 1 to 2 GB it books. Only a tool whose receipt vouches for its own program counts: one checked by a script (`hook`) or that must hold more than its program is asked every time. Never throws.
 * @see ../../../🧰️tool-setup/🧾️receipts/🟦️.ts */
export function keptToolsV1(input:Readonly<{context:ToolContextV1;receipts:ToolSetupReceiptsV1;rows?:(id:string)=>ToolRowV1|undefined}>):KeptToolsV1{
 const {context,receipts}=input,row=(id:string):ToolRowV1|undefined=>{try{const found=input.rows===undefined?toolRowsV1([id],context.environment)[0]:input.rows(id);return found===undefined||found.probe.mode==="hook"||found.complete!==undefined?undefined:found;}catch{return undefined;}};
 return Object.freeze({
  current(id){
   const found=row(id),receipt=found===undefined?undefined:currentToolReceiptV1(found,context,receipts);if(found===undefined||receipt===undefined)return false;
   try{return locateToolV1(found,receipt.pin,context)===receipt.location;}catch{return false;}
  },
  remember(id){
   const found=row(id);if(found===undefined)return;
   try{const pin=resolvePinV1(found,context),location=locateToolV1(found,pin,context);if(location!==undefined)rememberToolV1(found,{id,pin,found:pin,status:"ok",location},receipts);}catch{}
  },
 });
}

/** 🏠️ The receipts of this machine's tools for the checkout `root`; `undefined` when they cannot be opened, then every tool is asked. */
export async function machineKeptToolsV1(root:string,environment:Readonly<Record<string,string|undefined>>):Promise<KeptToolsV1|undefined>{
 try{
  const {systemToolContextV1,systemToolReceiptsV1}=await import("../../../🧰️tool-setup/⌨️command/🟦️.ts"),control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))},context=systemToolContextV1(root,control,environment);
  return keptToolsV1({context,receipts:systemToolReceiptsV1(root,context.toolsRoot)});
 }catch{return undefined;}
}
