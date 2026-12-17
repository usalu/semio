/** 🫧️ Contract: what a host could give out once every run of ours ended counts the compressor share the sample withholds under pressure, so a pressure that is not normal never refuses work for good; the vectors are shared with the Rust twin
 * @see ./🧫️fixtures/🔣️.json
 * @see ./🐍️.py
 * @see ./🦀️.rs */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readHostCapacityPolicyV1,hostFloorMegabytesV1,type HostSampleV1} from "../../📏️decision/🟦️.ts";
import {hostPossibleMegabytesV1} from "../../⛓️hold-and-wait/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const base=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),policy={...base,memory:{...base.memory,compressedReclaimBasisPoints:fixture.reclaimBasisPoints,budgetBasisPoints:fixture.budgetBasisPoints}};
const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as number[][];})();

fixture.cases.forEach((row,index)=>test(`${row.name}: the settled reach equals the oracle`,()=>{
 const host:Pick<HostSampleV1,"totalMegabytes"|"availableMegabytes"|"pressure"|"compressedMegabytes">={totalMegabytes:row.total,availableMegabytes:row.available,pressure:row.pressure as "normal",...row.compressed===null?{}:{compressedMegabytes:row.compressed}};
 expect(hostFloorMegabytesV1(policy,host)).toBe(row.floor);
 const reach=hostPossibleMegabytesV1(policy,host,row.ours===0?[]:[{reservedMegabytes:row.ours,observedMegabytes:row.ours}]);
 expect([reach.possibleMegabytes,reach.foreignMegabytes]).toEqual(expected[index]!);
}));
