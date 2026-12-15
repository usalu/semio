import {existsSync,renameSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";

/** 📌️ The shipped build policy with the admission floor pinned to the 12.5 percent the head of the line at the 60 s the vectors were authored at (the shipped 1800 s is the subject of `🚦️starvation`), the backfill horizon left out (the conservative margin of `🪂️easy-backfill` stays), the backfill allowance and the light lane left out (the lane's own contract is `🛤️light-lane`) (its own contract is `🪂️allowance-backfill`) the vectors of the gate tests were authored at: their arithmetic (spare, reserved, head of line) is the subject of those tests, never the tuned floor, which the single-source test `🛡️warden/🧪️tests/🧱️shared-floor` pins against the warden guard line.
 * @see ../🧊️retained-bound/🟦️.ts */
const {backfill:_horizon,...horizonless}=shipped.hostCapacity.wait,classicWait={...horizonless};
const {lightLane:_lane,...classicHost}=shipped.hostCapacity;
/** 📌️ The shipped host policy with the light lane at its full size on every host (the host scaling `lightLane.scaleBasisPoints` is the subject of `🪟️lane-scale`), for the vectors authored on hosts of 16 GB with the full lane. */
const {scaleBasisPoints:_scale,...fullLane}=shipped.hostCapacity.lightLane;
export const fullLaneHostPolicyV1=Object.freeze({...shipped.hostCapacity,lightLane:fullLane});
export const pinnedBuildPolicyV1=Object.freeze({...shipped,hostCapacity:{...classicHost,wait:{...classicWait,headOfLineMilliseconds:60000},memory:{...shipped.hostCapacity.memory,floorBasisPoints:1250}}});

/** 📌️ The pinned policy as a file in the temporary directory (its content decides its name), for the independent Python oracles that read the policy from `POLICY`: they model the same floor as the TypeScript under test. */
export function pinnedPolicyFileV1():string{
 const text=JSON.stringify(pinnedBuildPolicyV1),path=join(tmpdir(),`semio-pinned-policy-${new Bun.CryptoHasher("sha256").update(text).digest("hex").slice(0,16)}.json`);
 if(!existsSync(path)){const part=`${path}.${process.pid}`;writeFileSync(part,text);renameSync(part,path);}
 return path;
}
