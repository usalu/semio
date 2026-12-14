import {createHash} from "node:crypto";
import {concurrentEditV1} from "../../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🔎️ Observes one canonical candidate path during compiler source discovery. */
export type CargoSourceDiscoveryProbeV1=Readonly<
 {path:string;kind:"absent"} |
 {path:string;kind:"file";digest:string;bytes:number}
>;

/** 🧮️ Derives the observed fact from the bytes used by the source resolver. */
export function cargoSourceDiscoveryProbeV1(path:string,bytes:Uint8Array|null):CargoSourceDiscoveryProbeV1 {
 if(bytes===null)return Object.freeze({path,kind:"absent"});
 return Object.freeze({path,kind:"file",digest:createHash("sha256").update(bytes).digest("hex"),bytes:bytes.byteLength});
}

/** 🔍️ Refuses changes to one previously observed discovery fact. */
export function requireConsistentCargoSourceDiscoveryProbeV1(previous:CargoSourceDiscoveryProbeV1,observation:CargoSourceDiscoveryProbeV1):void {
 if(previous.path!==observation.path)throw Error("Exact Cargo Source discovery path required");
 if(previous.kind!==observation.kind)throw concurrentEditV1(observation.kind==="absent"?"vanished":"appeared",observation.path,"Cargo Source discovery changed since observation","snapshot");
 if(previous.kind==="file"&&observation.kind==="file"&&(previous.digest!==observation.digest||previous.bytes!==observation.bytes))throw concurrentEditV1("bytes",observation.path,"Cargo Source discovery changed since observation","snapshot");
}

/** 🪢️ Retains one consistent fact per path across closure reads and memo reuse. */
export function retainCargoSourceDiscoveryProbesV1(probes:Map<string,CargoSourceDiscoveryProbeV1>,observations:Iterable<CargoSourceDiscoveryProbeV1>):void {
 for(const observation of observations){
  const previous=probes.get(observation.path);
  if(previous)requireConsistentCargoSourceDiscoveryProbeV1(previous,observation);
  else {
   if(probes.size>=schema.definitions.maximumPaths.const)throw Error("Cargo Source discovery path budget exceeded");
   probes.set(observation.path,observation);
  }
 }
}
