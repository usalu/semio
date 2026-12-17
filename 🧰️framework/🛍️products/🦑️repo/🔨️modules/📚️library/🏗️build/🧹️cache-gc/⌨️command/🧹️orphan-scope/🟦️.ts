/** 🧹️ Runs global orphan maintenance only for a real unscoped collection. */
export async function runGlobalOrphanSweepsV1(request:Readonly<{only?:ReadonlySet<string>;dryRun:boolean}>,images:()=>Promise<void>,roots:()=>Promise<void>):Promise<void>{
 if(request.only!==undefined||request.dryRun)return;
 await images();
 await roots();
}
