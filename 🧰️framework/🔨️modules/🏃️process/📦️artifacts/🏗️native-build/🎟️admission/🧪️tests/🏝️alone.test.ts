/** 🏝️ Contract: a lone unit runs within the memory grant its build holds, never in a queue of its own build, and a unit above the grant by at most the tolerance runs there when the host has the memory.
 * @see ../🟦️.ts (`admissionAloneV1`, `admissionBoundsV1`)
 * @see ../🏔️ceiling/🟦️.ts (`decideGrantGrowthV1`) */
import {expect,test} from "bun:test";
import {ADMISSION_POLICY_V1,admissionAloneV1,admissionBoundsV1,decideGrantGrowthV1,type GrowthHostV1} from "../🟦️.ts";

const MiB=1048576,grant=6433*MiB,input={foreignBytes:550*MiB,grantBytes:grant,waitedMilliseconds:0,stallMilliseconds:ADMISSION_POLICY_V1.bounds.stallMilliseconds,toleranceBasisPoints:ADMISSION_POLICY_V1.growth.toleranceBasisPoints};
const host=(available:number):GrowthHostV1=>({origin:"local",totalMegabytes:16384,floorMegabytes:3276,interactiveReserveMegabytes:3900,budgetBasisPoints:9000,availableMegabytes:available});

test("Law: the broker of a granted component build owns the machine above the floor, so its unit budget is the grant and not a share of the cores (the 725 MB budget of the loop of 2026-12-15)",()=>{
 const bounds=admissionBoundsV1(16384*MiB,1,10,true),shared=admissionBoundsV1(16384*MiB,1,10,false);
 expect(Math.floor((shared.physicalBytes-shared.reserveBytes)/MiB)).toBe(1228);
 expect(Math.min(bounds.physicalBytes-bounds.reserveBytes,grant)).toBe(grant);
});

test("Law: a lone unit of 6144 MB beside 550 MB of driver in a 6433 MB grant runs at once when the host has 6956 MB available, and a unit of 6718 MB runs within the grant, while 6956 MB or 6759 MB do not",()=>{
 const alone=(predicted:number,available:number|undefined,waited=0)=>admissionAloneV1({...input,predictedBytes:predicted*MiB,availableBytes:available===undefined?undefined:available*MiB,waitedMilliseconds:waited});
 expect(alone(6144,6956)).toBe(true);
 expect(alone(6718,6956)).toBe(true);
 expect(alone(6654,6956)).toBe(true);
 expect(alone(6759,6956)).toBe(false);
 expect(alone(6718,6500)).toBe(false);
 expect(alone(6144,undefined)).toBe(false);
 expect(alone(6144,undefined,ADMISSION_POLICY_V1.bounds.stallMilliseconds)).toBe(true);
 expect(alone(5800,undefined)).toBe(true);
});

test("Law: a need up to the tolerance above the grant is carried at the grant when the host available memory covers it, never waited for as growth",()=>{
 const decide=(need:number,available:number)=>decideGrantGrowthV1({needMegabytes:need,grantMegabytes:6433,local:host(available),fleet:undefined,toleranceBasisPoints:ADMISSION_POLICY_V1.growth.toleranceBasisPoints}).kind;
 expect(decide(6654,6956)).toBe("tolerated");
 expect(decide(6718,6956)).toBe("tolerated");
 expect(decide(6694,6956)).toBe("tolerated");
 expect(decide(6755,6956)).toBe("wait");
 expect(decide(6718,6700)).toBe("wait");
 expect(decide(6433,100)).toBe("fits");
 expect(decideGrantGrowthV1({needMegabytes:6718,grantMegabytes:6433,local:host(6956),fleet:undefined}).kind).toBe("wait");
});
