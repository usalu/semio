/** 💽️ Bounds a declared envelope by the physical volume that actually stores it. */
export function boundedLaneGrowthVolumeV1(volume:Readonly<{volumeBytes:number;freeBytes:number;unmeasured?:true}>,hostAvailable:number):Readonly<{volumeBytes:number;freeBytes:number}>{
 if(volume.unmeasured||!Number.isSafeInteger(volume.volumeBytes)||volume.volumeBytes<1||!Number.isSafeInteger(volume.freeBytes)||volume.freeBytes<0||!Number.isSafeInteger(hostAvailable)||hostAvailable<0)throw Error("Measured physical lane headroom required");
 return Object.freeze({volumeBytes:volume.volumeBytes,freeBytes:Math.min(volume.freeBytes,hostAvailable)});
}

/** 🗣️ Selects the refusal belonging to the limiting source. */
export function laneGrowthRefusalKeyV1(hostBound:boolean):"laneGrowthPhysicalRefused"|"laneGrowthRefused"{return hostBound?"laneGrowthPhysicalRefused":"laneGrowthRefused";}
