/** 🧯️ The self-reinstall brake where the environment of `repo land` and `repo stage` enters: while the hold `self-reinstall` or `native` is held, every child starts with the heal of the installed binary switched off.
 * @see ../../✋️holds/🟦️.ts `selfReinstallBrakeForRootV1` */
import {buildHoldRowsForRootV1,selfReinstallBrakeForRootV1,selfReinstallBrakeOwnedV1,selfReinstallBrakeV1} from "../../✋️holds/🟦️.ts";

/** 🧯️ The braked environment and the way back for this process. */
export type LandBrakeV1=Readonly<{environment:NodeJS.ProcessEnv;release:()=>void}>;

/** 🧯️ Reads the two holds once and returns the environment to hand on; while held it also brakes `process.env` until `release`, for the code that starts children from it. Bun hands a synchronous spawn without `env` the environment the process started with, so a synchronous spawn of `repo` names its `env`. */
export function landBrakeV1(root:string,environment:NodeJS.ProcessEnv):LandBrakeV1{
 const native=buildHoldRowsForRootV1(root,["native"])[0]!.held;
 const braked=native?selfReinstallBrakeV1(true,environment):selfReinstallBrakeForRootV1(root,environment);
 const owned=selfReinstallBrakeOwnedV1(braked),before=owned.map(name=>[name,process.env[name]] as const);
 for(const name of owned)process.env[name]=braked[name];
 return {environment:braked,release:()=>{for(const [name,value] of before)if(value===undefined)delete process.env[name];else process.env[name]=value;}};
}
