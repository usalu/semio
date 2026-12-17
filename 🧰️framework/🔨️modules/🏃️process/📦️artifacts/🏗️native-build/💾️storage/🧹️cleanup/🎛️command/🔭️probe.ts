import{captureOwnedCommandV1,captureOwnedCommandResultV1}from"../../../../../🎛️owned-execution/🟦️.ts";
import{requireNativeImageCensusV1,type NativeImageCommandRunnerV1}from"../../🍎️image/🔁️detach/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../🔒️leases/🟦️.ts";

/** 🔭️ Runs the backing probe under its original owner, retaining complete census streams and terminal status. */
export function nativeImageOwnedProbeRunnerV1(cwd:string,control:ResourceLeaseControl,output:Readonly<{maximumBytes:number;maximumLines:number}>):NativeImageCommandRunnerV1{
 return async(program,args,signal,expected)=>{
  if(signal!==undefined&&signal!==control.signal)throw Error("Original Native probe signal required");
  if(expected?.holderCensus){const result=await captureOwnedCommandResultV1(program,args,cwd,{control,output:{...output,overflow:"refuse"}});return requireNativeImageCensusV1(program,args,result,expected);}
  if(expected!==undefined)throw Error("Only the typed Native holder census has alternate exit statuses");
  return captureOwnedCommandV1(program,args,cwd,{control,output});
 };
}
