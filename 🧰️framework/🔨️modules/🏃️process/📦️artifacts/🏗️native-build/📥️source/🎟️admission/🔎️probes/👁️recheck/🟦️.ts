import {concurrentEditV1} from "../../../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../🔒️leases/🟦️.ts";
import {isRepoErrorV1} from "../../../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import {createPhysicalCargoSourceReaderV1} from "../../📖️read/🟦️.ts";
import {cargoSourceDiscoveryProbeV1,requireConsistentCargoSourceDiscoveryProbeV1,type CargoSourceDiscoveryProbeV1} from "../🟦️.ts";

/** 👁️ Re-observes admitted candidate paths with a per-file bound from their original discovery. */
export async function recheckCargoSourceDiscoveryV1(probes:Iterable<CargoSourceDiscoveryProbeV1>,rootFor:(path:string)=>string,control:ResourceLeaseControl):Promise<void> {
 checkResourceLeaseControl(control);
 const reader=createPhysicalCargoSourceReaderV1();
 let checked=0;
 for(const probe of probes){
  const maximumBytes=probe.kind==="file"?probe.bytes:0;
  let bytes:Uint8Array|null;
  try {
   bytes=await reader.read(probe.path,{version:1,root:rootFor(probe.path),maximumBytes,remainingFiles:1,expectedBytes:null},control);
  } catch(error) {
   if(isRepoErrorV1(error)&&error.key==="process.source.read-bytes-exceeded")throw concurrentEditV1(probe.kind==="absent"?"appeared":"bytes",probe.path,"Cargo Source discovery changed before use","snapshot");
   throw error;
  }
  requireConsistentCargoSourceDiscoveryProbeV1(probe,cargoSourceDiscoveryProbeV1(probe.path,bytes));
  if(++checked%256===0)await control.publish({resource:"cargo:source-discovery-recheck:"+checked,mode:"shared",elapsedMs:0});
  await control.yieldContinuation();
 }
 await reader.sweep(control);
 checkResourceLeaseControl(control);
}
