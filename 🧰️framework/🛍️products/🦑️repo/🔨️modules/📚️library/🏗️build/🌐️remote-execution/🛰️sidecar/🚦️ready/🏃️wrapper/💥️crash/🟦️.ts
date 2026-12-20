/** 💥️ The exit receipt of a wrapper that crashed: an error the wrapper code itself did not catch (a fault in the wrapper, not in its stage) writes its error to the log and ends the wrapper with the exit status `exit` through `end`, so the supervisor reads an exit file and a status instead of a process that vanished without a trace. Installed once; a second crash while ending falls back to the plain exit.
 * @see ../🟦️.ts the wrapper
 * @see ../🧪️tests/🟦️.ts */
export function installWrapperCrashExitV1(input:Readonly<{exit:number;on:(event:"uncaughtException"|"unhandledRejection",handler:(error:unknown)=>void)=>unknown;print:(text:string)=>void;end:(exit:number)=>void;fallback:(exit:number)=>void}>):void{
 let crashed=false;
 const handler=(error:unknown):void=>{
  if(crashed)return input.fallback(input.exit);
  crashed=true;
  try{const detail=error instanceof Error?error.stack??`${error.name}: ${error.message}`:String(error);input.print(`wrapper crashed: ${detail} / Wrapper abgestürzt: ${detail}`);input.end(input.exit);}catch{input.fallback(input.exit);}
 };
 input.on("uncaughtException",handler);input.on("unhandledRejection",handler);
}
