import{fleetCollectBothV1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1}from"../🟦️.ts";
import{reapHelperDaemonsV1,type HelperReapPortsV1}from"../../../../🤝️shared-worktree/🌿️git/🧯️daemons/🟦️.ts";

/** 👯️ The collector of the class `fsmonitor-daemons`, explicit like `stale-daemon`: ends the git file system monitor daemons of this machine that do not serve (git reports none running for their repo) and the older ones of a repo that git started twice, so at most one daemon per repo lives; a group whose newest daemon is still settling or whose age is unreadable stays, and a daemon that survives its termination is kept with `terminate-failed`. A dry run only says what would end (with the same confirmation delay for an orphan verdict). Items are the ended daemons, each with the reason `superseded` or `orphan`; nothing but a git daemon of a repo is ever signalled, and only while it still has the age it was judged at.
 * @see ../../../../🤝️shared-worktree/🌿️git/🧯️daemons/🧬️schema/🔣️.json */
export async function collectFsmonitorDaemonsV1(ports:HelperReapPortsV1,options:Readonly<{dryRun:boolean;signal?:AbortSignal;report?(line:string):void}>):Promise<FleetCollectClassOutcomeV1>{
 options.signal?.throwIfAborted();
 const pass=await reapHelperDaemonsV1({ports:options.dryRun?{...ports,terminate:async()=>true}:ports,signal:options.signal}),items:FleetCollectItemV1[]=[],keptItems:FleetCollectItemV1[]=[],counts=new Map<string,number>();
 const keep=(path:string,reason:string):void=>{counts.set(reason,(counts.get(reason)??0)+1);keptItems.push({path,bytes:0,reason});options.report?.(fleetCollectBothV1("item.kept",{path,bytes:"0 B",reason:fleetCollectBothV1(`reason.${reason}`)}));};
 for(const row of pass.reaped){
  const path=`git fsmonitor ${row.pid}: ${row.repo}`;
  items.push({path,bytes:0,reason:row.reason});
  options.report?.(fleetCollectBothV1(options.dryRun?"item.would-remove":"item.remove",{path,bytes:"0 B",reason:fleetCollectBothV1(`reason.${row.reason}`)}));
 }
 for(const row of pass.failed){const path=`git fsmonitor ${row.pid}: ${row.repo}`;keep(path,"terminate-failed");options.report?.(fleetCollectBothV1("item.failed",{path,message:fleetCollectBothV1("reason.terminate-failed")}));}
 for(const row of pass.deferred)keep(`git fsmonitor: ${row.repo}`,row.defer);
 const kept:FleetCollectKeptV1[]=[...counts].map(([reason,count])=>({reason,count,bytes:0})).sort((first,second)=>second.count-first.count||(first.reason<second.reason?-1:1));
 return{bytes:0,kept,keptItems:keptItems.sort((first,second)=>first.path<second.path?-1:1),items:items.sort((first,second)=>first.path<second.path?-1:1)};
}
