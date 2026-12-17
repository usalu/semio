import {expect,test} from "bun:test";
import {SCRIPT_PROCESS_INVOCATION_ENV} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {prepareRootPlaygroundBirthV1} from "../🟦️.ts";

test("fresh valid playground birth completes before root admission and reuses its result",async()=>{
 const events:string[]=[],capabilities={launches:["generated"]};
 const prepared=await prepareRootPlaygroundBirthV1(["dev","playground","layout","react","prototype"],{},async()=>{events.push("generated-admitted","generated-released");return capabilities;});
 events.push("root-admitted");
 expect(prepared).toBe(capabilities);
 expect(events).toEqual(["generated-admitted","generated-released","root-admitted"]);
});

test("received, invalid and unrelated invocations do not resolve a fresh playground birth",async()=>{
 let calls=0;const resolve=async()=>{calls++;return {};};
 expect(await prepareRootPlaygroundBirthV1(["dev","playground","layout","react","prototype"],{[SCRIPT_PROCESS_INVOCATION_ENV]:"received"},resolve)).toBeUndefined();
 expect(await prepareRootPlaygroundBirthV1(["dev","playground","layout","wrong","prototype"],{},resolve)).toBeUndefined();
 expect(await prepareRootPlaygroundBirthV1(["dev","hub"],{},resolve)).toBeUndefined();
 expect(calls).toBe(0);
});
