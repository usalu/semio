import {lanePathsV1,measureLaneBytesV1} from "../../🧵️lane/🟦️.ts";
import {laneMessageV1} from "../../🚪️launch/🟦️.ts";
import {gcOutOfSpaceV1,measurePhysicalVolumeV1} from "../🟦️.ts";

const GIB=1024**3,gib=(bytes:number):string=>(bytes/GIB).toFixed(1);
/** 🚨️ Names the lane and the image when a compiler call failed because the image ran out of space: the failing call's own output says `No space left on device` (the operating system's error number, see `gc.outOfSpacePatterns`), and the wrapper that saw it prints this diagnosis in both languages beside the raw compiler error, so the cause is a full image of a named lane, never a compiler fault to debug. Answers whether it reported. Never throws. */
export function noteLaneOutOfSpaceV1(options:Readonly<{root:string;lane:string;crate:string;status:number;stderr:string;measure?:typeof measurePhysicalVolumeV1;write?:(line:string)=>void}>):boolean{
 try{
  if(options.status===0||!gcOutOfSpaceV1(options.stderr))return false;
  const path=lanePathsV1(options.root,options.lane).base,volume=(options.measure??measurePhysicalVolumeV1)(path,1),parameters={crate:options.crate,lane:options.lane,image:path,freeGib:gib(volume.freeBytes),volumeGib:gib(volume.volumeBytes),laneGib:gib(measureLaneBytesV1(options.root,options.lane))};
  (options.write??(line=>{process.stderr.write(line+"\n");}))((["en","de"] as const).map(language=>laneMessageV1("laneOutOfSpace",parameters,language)).join("\n"));
  return true;
 }catch{return false;}
}
