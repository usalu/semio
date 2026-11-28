import{fleetFindingsOfWatchV1,type WatchFleetFindingV1,type WatchLanguageV1}from"../🟦️.ts";
import{scanWatchDirectoryV1,watchDirectoryV1}from"../🗄️store/🟦️.ts";

/** 🚢️ The fleet status reader of the watchdog: reads the operation registry of the checkout (no process is asked, so it answers in milliseconds), and returns the findings in the row shape of the fleet status `Finding` plus the source row. It is wired in `🚢️fleet-status` by concatenating `findings` with its own before sorting.
 * @see ../../🚢️fleet-status/📥️readers/🟦️.ts the readers it joins */
export type WatchFleetContextV1=Readonly<{root:string;environment:NodeJS.ProcessEnv;language:WatchLanguageV1;now:()=>number;alive?:(pid:number)=>boolean}>;
export type WatchFleetReadV1=Readonly<{source:Readonly<{id:"watchdog";ok:boolean;milliseconds:number;error?:string}>;findings:readonly WatchFleetFindingV1[];operations:number}>;

export async function readFleetWatchV1(context:WatchFleetContextV1):Promise<WatchFleetReadV1>{
 const began=Date.now();
 try{
  const scan=scanWatchDirectoryV1(watchDirectoryV1(context.root,context.environment),{now:context.now(),alive:context.alive,prune:false});
  return{source:{id:"watchdog",ok:true,milliseconds:Date.now()-began},findings:fleetFindingsOfWatchV1(scan.findings,context.language),operations:scan.records};
 }catch(error){return{source:{id:"watchdog",ok:false,milliseconds:Date.now()-began,error:String((error as Error).message??error)},findings:[],operations:0};}
}
