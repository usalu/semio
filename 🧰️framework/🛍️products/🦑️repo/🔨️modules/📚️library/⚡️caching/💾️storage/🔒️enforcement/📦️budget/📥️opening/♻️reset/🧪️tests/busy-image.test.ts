import {expect,test} from "bun:test";
import {resetInactiveImageBusyV1} from "../🟦️.ts";

test("inactive reset defers when the mounted image has holders or census fails",async()=>{
 let calls=0;
 expect(await resetInactiveImageBusyV1("darwin","/image",async root=>{calls++;expect(root).toBe("/image");return 1})).toBe(true);
 expect(await resetInactiveImageBusyV1("darwin","/image",async()=>0)).toBe(false);
 expect(await resetInactiveImageBusyV1("darwin","/image",async()=>{throw Error("census failed")})).toBe(true);
 expect(await resetInactiveImageBusyV1("linux","/image",async()=>{calls++;return 1})).toBe(false);
 expect(calls).toBe(1);
});
