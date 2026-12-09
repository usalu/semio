import difflib
from pathlib import Path

base=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready")
ticket=Path(__file__).parent
changes=[]

def edit(path,replacements):
    old=path.read_text();new=old
    for before,after in replacements:
        assert new.count(before)==1,(str(path),before[:100],new.count(before))
        new=new.replace(before,after,1)
    changes.append((path,old,new))

source=base/"🟦️.ts"
edit(source,[
 ('import{GRAPH_PLAN_GROWING_BASIS_POINTS_V1}from', 'import{GRAPH_PLAN_GROWING_BASIS_POINTS_V1,type HostWaiterV1}from'),
 (';planBusy?:boolean;replicaBehind?:boolean;now:number}>;', ';planBusy?:boolean;foregroundBusy?:boolean;replicaBehind?:boolean;now:number}>;'),
 (' if(!input.memoryOk)return act("wait",index,"memory-low",P.memoryPollMilliseconds);\n', ' if(!input.memoryOk)return act("wait",index,"memory-low",P.memoryPollMilliseconds);\n if(input.foregroundBusy===true)return act("wait",index,null,P.memoryPollMilliseconds);\n'),
 ('/** 🧱️ The signatures of a launcher older than the checkout:', '''/** 🚏️ Detects older ordinary managed work in the existing live capacity waiter view. */
export function readyAgedWaiterV1(waiters:readonly HostWaiterV1[],now:number,aging:number):boolean{
 return waiters.some(row=>row.request.priority!=="lent"&&row.request.install!==true&&row.request.quiet!==true&&row.request.elastic!==true&&row.grow!==true&&row.upgrade!==true&&now-(row.request.queuedSinceMs??row.arrivedAtMs)>=aging);
}

/** ⏳️ Uses only bounded prior readiness evidence to defer a new installation, never a bootstrap repair. */
export function readyForegroundDeferV1(input:Readonly<{installed:boolean;marker:boolean;readyMs:number|null;now:number;installStage:boolean;staleLauncher:boolean;inflight:boolean;waiting:boolean;startedMs:number;maximum:number}>):boolean{
 return input.installed&&input.marker&&input.readyMs!==null&&input.now>=input.readyMs&&input.now-input.readyMs<=P.refreshMaximumAgeMilliseconds&&input.installStage&&!input.staleLauncher&&!input.inflight&&input.waiting&&input.now>=input.startedMs&&input.now-input.startedMs<input.maximum;
}

/** 🧱️ The signatures of a launcher older than the checkout:'''),
 ('memoryWaitSaid=false,yieldSaid=false,refreshStage', 'memoryWaitSaid=false,yieldSaid=false,foregroundSaid=false,foregroundKey="",foregroundSince=undefined as number|undefined,refreshStage'),
 ('planBusy?():boolean;replicaBacklog?', 'planBusy?():boolean;foregroundBusy?():boolean;replicaBacklog?'),
 ('   const decision=readyDecideV1({server:false,digest,stages,done,marker,repo,human:ports.human(),yield:yielding,planBusy:', '''   const foregroundIndex=readyStaleIndexV1(stages,done,repo),key=`${plan[foregroundIndex]?.name}\\0${stages[foregroundIndex]?.digest}`;
   if(key!==foregroundKey){foregroundKey=key;foregroundSince=undefined;}
   const foreground={installed:repo&&installedNow!==undefined,marker,readyMs:state.readyMs,now,installStage:plan[foregroundIndex]?.installsBinary===true,staleLauncher:state.failure?.code==="stale-launcher",inflight:ports.inflight?.()!=null,waiting:ports.foregroundBusy?.()===true,maximum:BUILD_HOST_CAPACITY_POLICY_V1.wait.agingMilliseconds};
   if(foregroundSince===undefined&&readyForegroundDeferV1({...foreground,startedMs:now}))foregroundSince=now;
   const deferForeground=foregroundSince!==undefined&&readyForegroundDeferV1({...foreground,startedMs:foregroundSince});
   const decision=readyDecideV1({server:false,digest,stages,done,marker,repo,human:ports.human(),yield:yielding,foregroundBusy:deferForeground,planBusy:'''),
 ('   const base:Partial<ReadyStatusV1>=', '   if(decision.action===\"wait\"&&decision.code===null&&deferForeground){if(!foregroundSaid){foregroundSaid=true;ports.say(\"an older managed request is waiting; background installation is deferred / eine ältere verwaltete Anfrage wartet; die Hintergrundinstallation wird verschoben\");}}else foregroundSaid=false;\n   const base:Partial<ReadyStatusV1>='),
 ('  planBusy:()=>readyLocalPlanBusyV1(directory),','  planBusy:()=>readyLocalPlanBusyV1(directory),\n  foregroundBusy:()=>{try{return readyAgedWaiterV1(readWaiters(directory,Date.now(),BUILD_HOST_CAPACITY_POLICY_V1,undefined,false),Date.now(),BUILD_HOST_CAPACITY_POLICY_V1.wait.agingMilliseconds);}catch{return false;}},'),
])
patch=[]
for path,old,new in changes:
    patch.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
ticket.joinpath("ready-foreground-fairness.patch").write_text("".join(patch))
print("staged bounded readiness foreground deferral")
