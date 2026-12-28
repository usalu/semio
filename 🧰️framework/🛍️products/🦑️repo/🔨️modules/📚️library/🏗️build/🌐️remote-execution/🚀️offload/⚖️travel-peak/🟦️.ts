/** ⚖️ The size a compile unit takes with it to another machine, and where it comes from.
 * @see ../🧬️schema/🔣️.json (`Policy.peak.travel`)
 * @see ./🧪️tests/🟦️.ts */
import {readdirSync,statSync} from "node:fs";
import {join} from "node:path";
import {cargoPeakHintPathV1,readCargoPeakHintV1,type CargoUnitKindV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {OFFLOAD_POLICY_V1,offloadCrateTypesOfV1,offloadEmitKindsV1,offloadKilledPeakMegabytesV1,offloadPeakMegabytesV1,offloadUnitPeakMegabytesV1} from "../📐️policy/🟦️.ts";
import {offloadDeclaredThreadsV1,readUnitPeakV1,unitPeakIsAtLeastV1,unitPeakIsSummedV1} from "../🚦️admission/🟦️.ts";
import {unitPeakKeyV1,unitProfileIdentityV1} from "../🪪️profile/🟦️.ts";

export type TravelPeakSourceV1="at-least"|"measured"|"measured-largest-process"|"measured-other-profile"|"predicted"|"default";
export type TravelPeakV1=Readonly<{megabytes:number;source:TravelPeakSourceV1}>;
type Input=Readonly<{root:string;crate:string;profile:string;types:readonly string[];target:string|undefined;args:readonly string[];environment:Readonly<Record<string,string|undefined>>}>;

const written=(path:string):number=>{try{return statSync(path).mtimeMs;}catch{return 0;}};

/** 💡️ The predicted peak of a package and unit kind with the time it was written, read through the gate's own reader; a missing or damaged folder is no hint. */
function hintV1(environment:Input["environment"],kind:CargoUnitKindV1,packageName:string):Readonly<{megabytes:number;writtenMs:number}>|undefined{
 try{
  const directory=hostCapacityDirectoryV1(environment),megabytes=readCargoPeakHintV1(directory,kind,packageName),path=cargoPeakHintPathV1(directory,kind,packageName);
  return megabytes===undefined||path===undefined?undefined:{megabytes,writtenMs:written(path)};
 }catch{return undefined;}
}

/** ⚖️ Takes the first source that knows: the unit's own measurement (a lower bound as it is, a complete one with the margin of the placement), a measurement of the crate under another profile when it is above the default, the hint of the capacity gate (capped; beside a measurement only when it is newer and larger), else the default. A unit that links (a test, a binary, a build script, a macro, a component) has a linker beside the compiler: a figure of a local run is only the larger of the two, so it travels as twice that up to the careful value of its kind, never below what was seen; with nothing known it takes that value. */
export function offloadTravelPeakV1(input:Input):TravelPeakV1{
 const peak=OFFLOAD_POLICY_V1.peak,travel=peak.travel,linked=offloadPeakMegabytesV1(input.types,input.target)>0,threads=offloadDeclaredThreadsV1(linked),margin=(megabytes:number)=>offloadUnitPeakMegabytesV1(megabytes,input.types,input.target);
 const own=unitPeakKeyV1(input.crate,input.profile),emit=offloadEmitKindsV1(input.args),packageName=input.environment.CARGO_PKG_NAME;
 const hint=packageName===undefined?undefined:hintV1(input.environment,emit.length>0&&!emit.includes("link")?"metadata":"linked",packageName);
 const types=offloadCrateTypesOfV1(input.args),links=(emit.length===0||emit.includes("link"))&&(types.length===0||types.some(type=>type!=="lib"&&type!=="rlib"));
 const debugProgram=links&&(types.length===0||types.includes("bin"))&&unitProfileIdentityV1(input.args).includes(";debuginfo=2;"),floor=!links?0:debugProgram?travel.debugProgramMegabytes:travel.linkedMegabytes;
 const predicted=hint===undefined?undefined:{megabytes:Math.max(floor,Math.min(hint.megabytes,travel.predictedMaximumMegabytes)),source:"predicted" as const};
 const measured=readUnitPeakV1(input.root,own,threads);
 const linkedFigure=(megabytes:number):number=>Math.max(margin(megabytes),Math.min(margin(2*megabytes),floor));
 if(measured!==undefined){
  const found:TravelPeakV1=unitPeakIsAtLeastV1(input.root,own)?{megabytes:Math.min(measured,peak.maximumMegabytes),source:"at-least"}:!links||unitPeakIsSummedV1(input.root,own)?{megabytes:margin(measured),source:"measured"}:{megabytes:linkedFigure(measured),source:"measured-largest-process"};
  return predicted!==undefined&&hint!.writtenMs>written(join(input.root,"c",own+".peak"))&&predicted.megabytes>found.megabytes?predicted:found;
 }
 let other=0;
 try{for(const name of readdirSync(join(input.root,"c"))){if(!name.endsWith(".peak"))continue;const key=name.slice(0,-5);if(key!==input.crate&&key.replace(/^[0-9a-f]{10}_/u,"")!==input.crate)continue;other=Math.max(other,readUnitPeakV1(input.root,key,threads)??0);}}catch{}
 if(other>0&&margin(other)>travel.unknownMegabytes)return {megabytes:margin(other),source:"measured-other-profile"};
 return predicted??{megabytes:Math.max(floor||travel.unknownMegabytes,offloadPeakMegabytesV1(input.types,input.target)),source:"default"};
}

/** 💀️ What a unit is known by after a worker ended it for memory: what it had reached, or what it was placed with if that is more, plus the declared share; a kill that brought no figure keeps the doubling rule. */
export function offloadAtLeastMegabytesV1(placed:number,observed:number|undefined):number{
 const peak=OFFLOAD_POLICY_V1.peak;
 if(observed===undefined)return offloadKilledPeakMegabytesV1(peak.killedExit,placed,undefined)!;
 return Math.min(peak.maximumMegabytes,Math.ceil(Math.max(placed,observed)*(100+peak.travel.atLeastPercent)/100));
}
