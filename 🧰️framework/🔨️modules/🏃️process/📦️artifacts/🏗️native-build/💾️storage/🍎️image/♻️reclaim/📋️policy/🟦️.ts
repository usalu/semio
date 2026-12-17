export type NativeImageReclaimRuleV1=Readonly<{reclaimFloorBytes:number;reclaimRatioPercent:number;reclaimTightHostFreeBytes:number}>;
/** 🧲️ Decides whether an image holds host blocks it no longer uses: the host allocation exceeds the bytes used inside by at least the floor and by the ratio; while the host volume is nearly full the floor is an eighth of it and the ratio no longer applies, because every returned block counts. Pure and language-agnostic. */
export function nativeImageReclaimDueV1(rule:NativeImageReclaimRuleV1,allocatedBytes:number,usedBytes:number,hostFreeBytes:number):boolean{
 const tight=hostFreeBytes<rule.reclaimTightHostFreeBytes,floor=tight?Math.floor(rule.reclaimFloorBytes/8):rule.reclaimFloorBytes;
 return allocatedBytes-usedBytes>=floor&&(tight||allocatedBytes*100>=usedBytes*rule.reclaimRatioPercent);
}
