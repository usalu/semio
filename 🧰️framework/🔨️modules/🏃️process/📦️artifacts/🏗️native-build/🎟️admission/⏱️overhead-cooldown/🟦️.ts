/** ⏱️ A parent growth request that timed out at a particular allowance and size. */
export type OverheadGrowthTimeoutV1=Readonly<{at:number;allowance:number;extra:number}>;

/** 🔁️ Reuses a recent timeout only for the same grant and an equally demanding or larger request. */
export function skipOverheadGrowthV1(timeout:OverheadGrowthTimeoutV1|undefined,now:number,allowance:number,extra:number,retryMilliseconds:number):boolean{
 return timeout!==undefined&&now>=timeout.at&&now-timeout.at<retryMilliseconds&&allowance===timeout.allowance&&extra>=timeout.extra;
}

/** 🧮️ Leaves unobserved host availability unknown when considering a retry. */
export function overheadGrowthRoomV1(host:Readonly<{availableMegabytes?:number;floorMegabytes:number;interactiveReserveMegabytes:number}>|undefined):number|undefined{
 return host?.availableMegabytes===undefined?undefined:host.availableMegabytes-host.floorMegabytes-host.interactiveReserveMegabytes;
}

/** 🧭️ Preserves the previous retry policy when availability was not observed. */
export function overheadGrowthMayReuseTimeoutV1(host:Readonly<{availableMegabytes?:number;floorMegabytes:number;interactiveReserveMegabytes:number}>|undefined,extra:number):boolean{
 const room=overheadGrowthRoomV1(host);return host===undefined||(room!==undefined&&room<extra);
}
