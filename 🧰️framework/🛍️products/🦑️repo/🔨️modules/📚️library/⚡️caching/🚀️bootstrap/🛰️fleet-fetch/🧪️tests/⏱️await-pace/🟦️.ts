/** ⏱️ Law: a wait for a peer's upload never spins: a fleet answer other than `stored` that comes back sooner than the minimum sleeps the rest, a stored answer or a slow answer sleeps nothing. */
import {expect,test} from "bun:test";
import {fleetInstallAwaitPaceV1} from "../../📦️install/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";

const minimum=(schema.definitions as Record<string,{const:Record<string,number>}>).Policy?.const.installAwaitMinimumMilliseconds??1000;

test("an instant answer that is not stored sleeps the minimum, a partial one the rest",()=>{
 expect(fleetInstallAwaitPaceV1(0,"pending")).toBe(minimum);
 expect(fleetInstallAwaitPaceV1(0,undefined)).toBe(minimum);
 expect(fleetInstallAwaitPaceV1(minimum/4,"held")).toBe(minimum*3/4);
});

test("a stored answer or one that already took the minimum sleeps nothing",()=>{
 expect(fleetInstallAwaitPaceV1(0,"stored")).toBe(0);
 expect(fleetInstallAwaitPaceV1(minimum,"pending")).toBe(0);
 expect(fleetInstallAwaitPaceV1(25000,"lapsed")).toBe(0);
});
