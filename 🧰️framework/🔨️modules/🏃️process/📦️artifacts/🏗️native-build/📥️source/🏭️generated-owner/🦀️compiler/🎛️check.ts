import {boundedLinesV1} from "../../../../../📥️capture/📄️lines/🟦️.ts";
import type {CargoCompilationGraphV1,CargoCompilationUnitV1} from "../../../🕸️units/🟦️.ts";
import type {DeferredCargoSourcesV1} from "../../🎟️admission/🟦️.ts";
import {cargoGeneratedCompilerUnitMatchesV1} from "./🟦️.ts";
import limits from "./🔣️check.json" with {type:"json"};

const {maximumLineBytes,maximumLines,maximumEvidenceBytes}=limits.properties;

/** 📜️ Frames the original Cargo child output without keeping its diagnostic stream. */
export function cargoCheckSourceFramesV1(output:AsyncIterable<Buffer>):AsyncIterable<string>{
 return boundedLinesV1(output,{maximumLineBytes:maximumLineBytes.const,maximumLines:maximumLines.const});
}

/** 🧬️ Keeps bounded selected proof for deferred generated inputs from one actual Cargo check. */
export class CargoCheckGeneratedEvidenceV1{
 private readonly packages=new Map<string,CargoCompilationUnitV1[]>();
 private readonly units:{message:Record<string,unknown>;evidence:{version:1;kind:"discovery";paths:never[];producer:null}}[]=[];
 private readonly buildScripts:Record<string,unknown>[]=[];
 private terminal?:boolean;
 private bytes=0;

 constructor(graph:CargoCompilationGraphV1,deferred:DeferredCargoSourcesV1){
  for(const unit of graph.units)if(deferred.has(unit.id)){
   const selected=this.packages.get(unit.packageId);
   if(selected)selected.push(unit);
   else this.packages.set(unit.packageId,[unit]);
  }
 }

 observe(line:string):string|undefined{
  let row:Record<string,unknown>|null;
  try{row=JSON.parse(line);}catch{return line+"\n";}
  if(!row||typeof row!=="object")return;
  if(row.reason==="compiler-message"){
   const rendered=(row.message as {rendered?:unknown}|undefined)?.rendered;
   return typeof rendered==="string"?rendered:undefined;
  }
  if(row.reason==="build-finished"){
   if(this.terminal!==undefined||typeof row.success!=="boolean")throw Error("One Cargo check terminal required");
   this.terminal=row.success;
   return;
  }
  if(row.reason!=="compiler-artifact"&&row.reason!=="build-script-executed"||typeof row.package_id!=="string")return;
  const selected=this.packages.get(row.package_id);
  if(!selected||row.reason==="compiler-artifact"&&!selected.some(unit=>cargoGeneratedCompilerUnitMatchesV1(unit,row)))return;
  if(this.terminal!==undefined)throw Error("Cargo generated source evidence followed its terminal");
  this.bytes+=Buffer.byteLength(line);
  if(this.bytes>maximumEvidenceBytes.const)throw Error("Cargo generated source evidence exceeded its bound");
  if(row.reason==="compiler-artifact")this.units.push({message:row,evidence:{version:1,kind:"discovery",paths:[],producer:null}});
  else this.buildScripts.push(row);
 }

 complete(status:number){
  if(status!==0||this.terminal!==true)throw Error("Successful original Cargo check terminal required");
  return {units:this.units,buildScripts:this.buildScripts};
 }
}
