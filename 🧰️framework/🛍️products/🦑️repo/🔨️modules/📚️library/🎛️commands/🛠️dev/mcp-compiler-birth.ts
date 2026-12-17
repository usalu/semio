/** 🗜️ Runs a cold funded birth only under consent and the live original cancellation. */
export async function runMcpCompilerBirthV1(signal:AbortSignal,present:()=>boolean,gate:()=>Promise<void>,birth:()=>Promise<void>):Promise<void>{
 signal.throwIfAborted();
 if(present())return;
 signal.throwIfAborted();
 await gate();
 signal.throwIfAborted();
 await birth();
 signal.throwIfAborted();
}
