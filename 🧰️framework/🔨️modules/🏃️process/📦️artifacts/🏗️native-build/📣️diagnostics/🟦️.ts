import{nativeProgressLanguagesV1}from"../../../🎛️owned-execution/🟦️.ts";
import diagnostics from"../🧬️schema/📣️diagnostics.json" with{type:"json"};
import releaseProgress from"./🧬️schema/release-progress.json" with{type:"json"};
import progressSchema from"../../../🧭️routing/📥️invocation/🏃️process/🧬️schema/📈️progress.json" with{type:"json"};
import type {UnitRecordV1} from "../🎟️admission/🟦️.ts";

/** 🔑️ Every diagnostic sentence of the native build. */
export type NativeBuildDiagnosticV1=keyof typeof diagnostics.const.labels.en;
const compilerRecords=diagnostics.const.compilerRecords as Readonly<{diagnostics:"diagnostics";machine:"compiler-records";reasons:readonly string[]}>;
export type CargoCompilerRecordOutputV1=typeof compilerRecords.diagnostics|typeof compilerRecords.machine;

/** 📥️ Decides whether a structured Cargo observation is repeated on the diagnostic stream. */
export function cargoCompilerRecordDiagnosticV1(reason:string,artifactRoot:string|undefined,output:CargoCompilerRecordOutputV1=compilerRecords.machine):boolean{
 return output===compilerRecords.machine&&Boolean(artifactRoot)&&compilerRecords.reasons.includes(reason);
}

/** 📊️ The completed facts emitted by this attempt's admission broker. */
export type ReleaseCompilerUnitOutcomeV1=Pick<UnitRecordV1,"exit"|"cache">;

/** 📈️ Counts only completed broker outcomes; the final turn reports any unpublished changes. */
export function createReleaseCompilerUnitProgressV1(output:CargoCompilerRecordOutputV1|undefined,now:()=>number=()=>performance.now()){
 if(output!==compilerRecords.diagnostics)return undefined;
 const policy=progressSchema.const.tooling,started=now();let cursor=0,restored=0,compiled=0,failed=0,last:number|undefined,published=0,finished=false;
 return {observe(units:readonly ReleaseCompilerUnitOutcomeV1[],settled=false){
  if(finished||units.length<cursor)return undefined;
  for(;cursor<units.length;cursor++){
   const unit=units[cursor];if(!unit||!Number.isSafeInteger(unit.exit))continue;
   if(unit.exit!==0)failed++;else if(unit.cache)restored++;else compiled++;
  }
  const total=restored+compiled+failed,at=now(),elapsed=Math.floor(at-started);if(settled)finished=true;
  if(total===published||total===0||total>policy.maximumCompleted||!Number.isSafeInteger(elapsed)||elapsed<0||elapsed>policy.maximumElapsedMilliseconds||last!==undefined&&at<last||!settled&&last!==undefined&&at-last<policy.minimumPublicationMilliseconds)return undefined;
  published=total;last=at;
  return {resource:policy.releaseUnits.resourcePrefix+[restored,compiled,failed].join(":"),mode:"shared" as const,elapsedMs:elapsed};
 }};
}

/** 📈️ Reports observed Cargo artifact counts at a bounded cadence while preserving the complete final count. */
export function createReleaseCompilerProgressV1(output:CargoCompilerRecordOutputV1|undefined,now:()=>number=()=>performance.now()):Readonly<{observe(record:unknown):Readonly<{resource:string;mode:"shared";elapsedMs:number}>|undefined;finish():Readonly<{resource:string;mode:"shared";elapsedMs:number}>|undefined}>|undefined{
 if(output!==compilerRecords.diagnostics)return undefined;
 const policy=releaseProgress.definitions.Protocol.const,started=now();
 let count=0,published=0,last:number|undefined,finished=false;
 const event=(at:number)=>{published=count;return{resource:policy.prefix+count,mode:policy.mode as "shared",elapsedMs:Math.max(0,at-started)};};
 return{
  observe(record){
   if(finished||typeof record!=="object"||record===null)return undefined;
   const row=record as {reason?:unknown;fresh?:unknown;filenames?:unknown};
   if(row.reason!=="compiler-artifact"||row.fresh!==false||!Array.isArray(row.filenames)||row.filenames.length===0)return undefined;
   count++;
   const at=now();
   if(last!==undefined&&at-last<policy.intervalMilliseconds)return undefined;
   last=at;
   return event(at);
  },
  finish(){
   if(finished)return undefined;
   finished=true;
   return count>published?event(now()):undefined;
  },
 };
}

/** 📣️ Renders one diagnostic in the language the environment chooses, in English and German when it chooses none; one line per language. */
export function nativeBuildDiagnosticLinesV1(key:NativeBuildDiagnosticV1,values:Readonly<Record<string,string|number>>,environment:Readonly<Record<string,string|undefined>>=process.env):readonly string[]{
 return nativeProgressLanguagesV1(environment).map(language=>diagnostics.const.labels[language][key].replace(/\{([A-Za-z]+)\}/gu,(_token,name:string)=>String(values[name]??"")));
}

/** 🪧️ A progress sink that prints the observation rows of the cargo provenance as sentences instead of JSON. */
export function cargoProvenanceConsoleSinkV1(kind:"provenance"|"recipe",environment:Readonly<Record<string,string|undefined>>=process.env,output:(line:string)=>void=line=>console.log(line)):(row:Readonly<{phase?:string;bytes:number;totalBytes:number;work:number;totalWork?:number}>)=>void{
 return row=>{for(const line of nativeBuildDiagnosticLinesV1(row.phase==="recheck"?"provenanceRechecking":kind==="recipe"?"recipeReading":"provenanceReading",{work:row.work,totalWork:row.totalWork??0,bytes:row.bytes,totalBytes:row.totalBytes},environment))output(line);};
}
