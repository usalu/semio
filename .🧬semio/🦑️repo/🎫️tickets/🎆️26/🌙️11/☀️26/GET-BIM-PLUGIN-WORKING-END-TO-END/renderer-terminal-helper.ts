export type RendererTerminalOutcomeV1 = "reused" | "produced" | "failed" | "cancelled";
export type RendererTerminalEventV1 = Readonly<{version:1;cut:string;package:string;outcome:RendererTerminalOutcomeV1;elapsedMs:number}>;

/** 🏁️ Reports one terminal result only after the package operation settles. */
export async function withRendererTerminalV1(cut:string,packageId:string,signal:AbortSignal,run:()=>Promise<"reused"|"produced">,report:(event:RendererTerminalEventV1)=>void,now:()=>number=()=>performance.now()):Promise<void>{
 const start=now();
 let outcome:RendererTerminalOutcomeV1;
 try {outcome=await run();signal.throwIfAborted();}
 catch(error){outcome=signal.aborted?"cancelled":"failed";report({version:1,cut,package:packageId,outcome,elapsedMs:Math.max(0,Math.round(now()-start))});throw error;}
 report({version:1,cut,package:packageId,outcome,elapsedMs:Math.max(0,Math.round(now()-start))});
}
