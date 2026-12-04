import {isAbsolute,join,relative,resolve,sep} from "node:path";
import limits from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/👁️drift/🔣️.json" with {type:"json"};
type CargoAdmittedSourceV1=Readonly<{path:string;digest:string}>;
type CargoSourceDriftV1=Readonly<{path:string;expected:string;observed:string}>;
type FailedCargoUnitV1=Readonly<{id:string;packageId:string;provenance:Readonly<{kind:string}>;sourceInputs:readonly CargoAdmittedSourceV1[];dependencies:readonly Readonly<{unit:string}>[]}>;

/** 🧭️ Accepts only actual Cargo compiler error package IDs already present in the admitted workspace graph. */
export function recordFailedCargoPackageV1(message:any,units:readonly FailedCargoUnitV1[],failed:Set<string>):void{
 if(message?.reason==="compiler-message"&&message.message?.level==="error"&&typeof message.package_id==="string"&&units.some(unit=>unit.provenance.kind==="workspace"&&unit.packageId===message.package_id))failed.add(message.package_id);
}

/** 🔍️ Checks authenticated admitted sources after an ordinary failed compiler exit. */
export async function failedLiveCargoSourceV1(snapshot:string,origin:string,admitted:ReadonlyMap<string,string>,rows:ReadonlyMap<string,string>,units:readonly FailedCargoUnitV1[],failed:ReadonlySet<string>,cancelled:()=>boolean,observe:(path:string)=>Promise<{sha256:string}>):Promise<CargoSourceDriftV1|undefined>{
 const byId=new Map(units.map(unit=>[unit.id,unit])),queue=units.filter(unit=>unit.provenance.kind==="workspace"&&failed.has(unit.packageId)),visited=new Set<string>(),priority:string[]=[];
 for(let index=0;index<queue.length;index++){
  const unit=queue[index]!;if(visited.has(unit.id))continue;visited.add(unit.id);
  if(unit.provenance.kind==="workspace")for(const input of unit.sourceInputs)priority.push(input.path);
  for(const edge of unit.dependencies){const next=byId.get(edge.unit);if(next&&!visited.has(next.id))queue.push(next);}
 }
 let checked=0;const seen=new Set<string>();
 function* candidates():Iterable<string>{yield* priority;yield* admitted.keys();}
 for(const source of candidates()){
  if(cancelled()||checked>=limits.maximumInputs)return;
  if(seen.has(source))continue;seen.add(source);
  const digest=admitted.get(source);if(digest===undefined)continue;
  const tail=relative(resolve(snapshot),resolve(source));
  if(!tail||isAbsolute(tail)||tail===".."||tail.startsWith(".."+sep)||rows.get(tail.split(sep).join("/"))!==digest)continue;
  checked++;
  const path=join(resolve(origin),tail);
  let claim:{sha256:string};try{claim=await observe(path);}catch{continue;}
  if(cancelled())return;
  if(claim.sha256!==digest)return {path,expected:digest,observed:claim.sha256};
 }
}
