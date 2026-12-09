import re,sys
d=sys.argv[1]
t=open(d+"/ready.ts",encoding="utf8").read()
def sub(old,new,count=1):
    global t
    assert t.count(old)==count,(old[:60],t.count(old))
    t=t.replace(old,new)
sub('|"plan-fleet-unfundable";','|"plan-fleet-unfundable"|"plan-busy";')
sub('herd?:ReadyHerdVerdictV1["action"];now:number}>;','herd?:ReadyHerdVerdictV1["action"];planBusy?:boolean;now:number}>;')
sub(' if(input.herd==="wait")return act("wait",index,"fleet-building"',' if(input.planBusy===true)return act("wait",index,"plan-busy",P.memoryPollMilliseconds);\n if(input.herd==="wait")return act("wait",index,"fleet-building"')
sub('releaseBuild?():boolean;herd?(','releaseBuild?():boolean;planBusy?():boolean;herd?(')
sub('yield:yielding,lease,inflight:','yield:yielding,planBusy:ports.inflight?.()==null&&ports.planBusy?.()===true,lease,inflight:')
sub(' for(const name of P.droppedEnvironment)delete env[name];\n',' for(const name of P.droppedEnvironment)delete env[name];\n for(const name of Object.keys(env))if(P.droppedEnvironmentPrefixes.some(prefix=>name.startsWith(prefix)))delete env[name];\n')
sub('  releaseBuild:()=>releaseBuildRunningV1(),\n','  releaseBuild:()=>releaseBuildRunningV1(),\n  planBusy:()=>readyLocalPlanBusyV1(directory),\n')
sub('import{hostCapacityDirectoryV1}from','import{readGrants,readWaiters}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";\nimport{BUILD_HOST_CAPACITY_POLICY_V1}from"../../../🌡️host-capacity/🟦️.ts";\nimport{GRAPH_PLAN_GROWING_BASIS_POINTS_V1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";\nimport{hostCapacityDirectoryV1}from')
sub('/** 🔩️ `repo` itself when','''/** 🕰️ Whether a graph plan of this machine is queued or still growing towards its reservation (`GRAPH_PLAN_GROWING_BASIS_POINTS_V1` of the grant): a readiness stage then waits (`plan-busy`) instead of competing with it for memory.
 * @see readyDecideV1 */
export function readyLocalPlanBusyV1(directory:string,now:number=Date.now()):boolean{
 try{
  const policy=BUILD_HOST_CAPACITY_POLICY_V1;
  return readWaiters(directory,now,policy,undefined,false).some(row=>row.request.operation==="graph-plan")||readGrants(directory,now,policy,undefined,undefined,false).some(row=>row.operation==="graph-plan"&&(row.observedMegabytes===null||row.observedMegabytes*10000<row.reservedMegabytes*GRAPH_PLAN_GROWING_BASIS_POINTS_V1));
 }catch{return false;}
}

/** 🔩️ `repo` itself when''')
open(d+"/ready.ts","w",encoding="utf8").write(t)
j=open(d+"/ready.json",encoding="utf8").read()
def jsub(old,new,count=1):
    global j
    assert j.count(old)==count,(old[:60],j.count(old))
    j=j.replace(old,new)
jsub('"capacityPriority": "interactive",','"capacityPriority": "batch",')
jsub('"droppedEnvironment": [','"droppedEnvironmentPrefixes": ["SEMIO_SEALED_"],\n        "droppedEnvironment": [')
jsub('"plan-fleet-unfundable"]}','"plan-fleet-unfundable", "plan-busy"]}')
jsub('          "fleet-building": "Another machine','          "plan-busy": "A graph plan of this machine is queued or still growing; stage {stage} waits until it has settled.",\n          "fleet-building": "Another machine')
jsub('          "fleet-building": "Eine andere','          "plan-busy": "Ein Graphplan dieser Maschine ist eingereiht oder wächst noch; Stufe {stage} wartet, bis er sich eingependelt hat.",\n          "fleet-building": "Eine andere')
open(d+"/ready.json","w",encoding="utf8").write(j)
