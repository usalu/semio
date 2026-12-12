/** 🛡️ Contract: the guards of the worktree run at most `GUARDS_DUTY_PERCENT_V1` percent of the time, whatever they cost, and never more often than the configured floor.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {nextDelayV1} from "../../🎣️tiers/🟦️.ts";
import {GUARDS_DUTY_PERCENT_V1} from "../🟦️.ts";

test("a run that costs 40 s on a hundred thousand files holds the next one back for 160 s, a cheap run keeps the configured floor",()=>{
 expect(GUARDS_DUTY_PERCENT_V1).toBe(20);
 expect(nextDelayV1(10_000,40_000,GUARDS_DUTY_PERCENT_V1)).toBe(160_000);
 expect(nextDelayV1(10_000,500,GUARDS_DUTY_PERCENT_V1)).toBe(10_000);
 expect(nextDelayV1(300_000,40_000,GUARDS_DUTY_PERCENT_V1)).toBe(300_000);
 expect(nextDelayV1(300_000,120_000,GUARDS_DUTY_PERCENT_V1)).toBe(480_000);
});
