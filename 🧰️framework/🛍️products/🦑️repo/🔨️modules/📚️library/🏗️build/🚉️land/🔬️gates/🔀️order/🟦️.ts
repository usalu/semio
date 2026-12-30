/** 🔀️ The order of a landing: which red ends it early, and which test files run first.
 * @see ../🟦️.ts `landRunGatesV1` */
import type {LandGateIdV1,LandGateRowV1} from "../🟦️.ts";

/** 🪙️ The checks that cost seconds: they all run to their end before any slow one starts. */
export const LAND_CHEAP_GATES_V1:readonly LandGateIdV1[]=Object.freeze(["lock-sync","debug-lines","dangling-imports","tool-check","limits","rust-workspace"]);

/** 🛑️ Whether a finished check settles that the landing cannot pass: a failed cheap check, or a failed slow one whose verdict is `caused` and that names the files it blames on the stage. A thrown fault of any check, an unnamed red of a slow one, `unverified` and `live-red` settle nothing. */
export const landGateEndsLandingV1=(row:Pick<LandGateRowV1,"id"|"status"|"verdict"|"blame">,thrown=false):boolean=>row.status==="failed"&&!thrown&&(LAND_CHEAP_GATES_V1.includes(row.id)||row.verdict==="caused"&&(row.blame?.length??0)>0);

/** 🥇️ The same test files, the ones in `first` ahead, each part in its given order. */
export const landTestOrderV1=(files:readonly string[],first:ReadonlySet<string>):readonly string[]=>Object.freeze([...files.filter(file=>first.has(file)),...files.filter(file=>!first.has(file))]);
