/** ⏱️ A parent growth request that timed out at a particular allowance and size. */
export type OverheadGrowthTimeoutV1=Readonly<{at:number;allowance:number;extra:number}>;

/** 🔁️ Reuses a recent timeout only for the same grant and an equally demanding or larger request. */
export function skipOverheadGrowthV1(timeout:OverheadGrowthTimeoutV1|undefined,now:number,allowance:number,extra:number,retryMilliseconds:number):boolean{
 return timeout!==undefined&&now>=timeout.at&&now-timeout.at<retryMilliseconds&&allowance===timeout.allowance&&extra>=timeout.extra;
}
