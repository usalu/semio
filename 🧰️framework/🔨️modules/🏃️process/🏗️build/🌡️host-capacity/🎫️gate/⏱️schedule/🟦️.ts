import {waitingDelayV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import type {HostScheduleV1} from "../📋️contract/🟦️.ts";

/** ⏱️ The real clock and timers of the gate: the only place that touches wall-clock time. `every` and `after` return the function that stops the timer and neither keeps the process alive; `delay` waits as a counted admission wait and ends with the signal. A test passes its own schedule so holder and requester are stepped by one manual clock.
 * @see ../📋️contract/🟦️.ts `HostScheduleV1` */
export const realHostScheduleV1:HostScheduleV1=Object.freeze({
 now:()=>Date.now(),
 every:(run,milliseconds)=>{const handle=setInterval(run,milliseconds);handle.unref?.();return()=>clearInterval(handle);},
 after:(run,milliseconds)=>{const handle=setTimeout(run,milliseconds);handle.unref?.();return()=>clearTimeout(handle);},
 delay:async(milliseconds,signal)=>{await waitingDelayV1(milliseconds,undefined,{signal});},
});
