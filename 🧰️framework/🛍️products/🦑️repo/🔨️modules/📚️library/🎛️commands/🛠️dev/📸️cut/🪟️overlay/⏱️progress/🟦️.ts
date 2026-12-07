import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** ⏱️ Reports elapsed monotonic time for one overlay phase. */
export function playgroundOverlayProgressV1(control:Pick<ResourceLeaseControl,"publish">,resource:string,intervalMilliseconds:number,now:()=>number=()=>performance.now()):(kind:"start"|"progress"|"finish")=>Promise<void>{
 const start=now();let last=start;
 return async kind=>{const current=now();if(kind!=="progress"||current-last>=intervalMilliseconds){last=current;await control.publish({resource,mode:"shared",elapsedMs:current-start});}};
}
