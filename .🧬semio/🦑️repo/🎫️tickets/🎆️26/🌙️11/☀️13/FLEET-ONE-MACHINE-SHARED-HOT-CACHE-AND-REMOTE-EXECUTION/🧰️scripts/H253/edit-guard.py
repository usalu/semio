import sys
sys.path.insert(0,"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H253")
import stage
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/"
def sub(path,pairs):
    p=stage.seed(B+path);s=open(p,encoding="utf8").read()
    for a,b in pairs:
        assert s.count(a)==1,(path,a[:60],s.count(a))
        s=s.replace(a,b)
    open(p,"w",encoding="utf8").write(s)
sub("🚦️guard/🟦️.ts",[
('import {collectCasV1,readCasUsageHintV1,recordCasMeasurementV1,','import {CAS_ADMISSION_V1,casAdmitVerdictV1,casEvictableBytesV1,casUsageStaleV1} from "../⚖️budget/🟦️.ts";\nimport {collectCasV1,readCasCensusV1,readCasUsageHintV1,recordCasMeasurementV1,'),
(' relieve?(request:Readonly<{root:string;targetFreeBytes:number;freeBytes:number;signal?:AbortSignal}>):Promise<void>;\n}>;',' relieve?(request:Readonly<{root:string;targetFreeBytes:number;freeBytes:number;signal?:AbortSignal}>):Promise<void>;\n evicting?(line:string):void;\n}>;'),
('measuring?:Promise<void>;background?:Promise<void>;','measuring?:Promise<void>;remeasuring?:Promise<void>;sweptAtMs?:number;evictingToldMs?:number;background?:Promise<void>;'),
('   state.checkedAt=at;state.scope=undefined;\n','   state.checkedAt=at;state.scope=undefined;\n   if(state.remeasuring===undefined&&casUsageStaleV1(state.hintAt,at,CAS_ADMISSION_V1))state.remeasuring=guard.remeasure().catch(()=>undefined).finally(()=>{state.remeasuring=undefined;});\n'),
('    if(options.refuseOverCap===true&&(decision.reason==="cap-exceeded"&&(!transient||intoReserve)||intoReserve&&decision.reason==="partition-high")){\n',
'''    if(options.refuseOverCap===true&&(decision.reason==="cap-exceeded"&&(!transient||intoReserve)||intoReserve&&decision.reason==="partition-high")){
     if(options.collect===undefined&&partition!==undefined){
      const census=await readCasCensusV1(root).catch(()=>undefined),usedBytes=bytes()??0,verdict=casAdmitVerdictV1({freeBytes:partition.freeBytes,reserveBytes,usedBytes,capBytes:quote.effective.capBytes,incomingBytes,evictableBytes:casEvictableBytesV1(census,now(),state.sweptAtMs)});
      if(verdict.action==="admit-evict"){
       state.sweeping??=guard.sweep(undefined,Number.POSITIVE_INFINITY).finally(()=>{state.sweeping=undefined;state.sweptAtMs=now();});
       if(options.evicting!==undefined&&(state.evictingToldMs===undefined||now()-state.evictingToldMs>=policy.progressMs*240)){
        state.evictingToldMs=now();const gib=(value:number):number=>Math.round(value/1073741824*100)/100,values={shortfallGib:gib(verdict.needBytes),usedGib:gib(usedBytes),capGib:gib(quote.effective.capBytes),freeGib:gib(partition.freeBytes),reserveGib:gib(reserveBytes),evictableGib:gib(casEvictableBytesV1(census,now(),undefined))};
        options.evicting(casTextV1("admittedEvicting","en",values)+" / "+casTextV1("admittedEvicting","de",values));
       }
       return Object.freeze({action:"collect-background" as const,reason:decision.reason});
      }
     }
'''),
])
sub("🗃️store/🟦️.ts",[
('guard?:CasGuardV1;refuseOverCap?:boolean}>;','guard?:CasGuardV1;refuseOverCap?:boolean;evicting?(line:string):void}>;'),
('createCasGuardV1({root,policy,now,...options.refuseOverCap?{refuseOverCap:true}:{}})','createCasGuardV1({root,policy,now,...options.refuseOverCap?{refuseOverCap:true}:{},...options.evicting?{evicting:options.evicting}:{}})'),
])
print("ok")
