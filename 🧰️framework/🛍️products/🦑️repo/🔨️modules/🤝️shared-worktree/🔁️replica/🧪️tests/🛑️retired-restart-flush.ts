/** 🛑️ Contract: a daemon that restarts publishes what it still holds first, but never while its origin is retired or sync is off (2026-12-11: a retired Windows worker republished old file contents on every restart of its watchdog loop). */
import {expect,test} from "bun:test";
import {flushesBeforeRestartV1} from "../🟦️.ts";

test("the restart flush is skipped for a retired origin and while sync is off",()=>{
 expect(flushesBeforeRestartV1(true,false)).toBe(true);
 expect(flushesBeforeRestartV1(true,true)).toBe(false);
 expect(flushesBeforeRestartV1(false,false)).toBe(false);
 expect(flushesBeforeRestartV1(false,true)).toBe(false);
});
