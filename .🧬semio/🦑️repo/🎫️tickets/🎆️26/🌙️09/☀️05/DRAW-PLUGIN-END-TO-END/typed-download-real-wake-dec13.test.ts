import {expect,test} from "bun:test";
import {makeWake} from "./wake.ts";
test("captured wake routes each MoreWork poll and retries outside serialized lane",async()=>{const h=makeWake();await h.wake(7,h.lease);await Promise.resolve();expect(h.polled()).toBe(2);expect(h.routed()).toBe(2);expect(h.retried()).toBe(1);expect(h.overlap()).toBe(false);});
test("retired activation refuses before polling successor",async()=>{const h=makeWake();h.retire();await expect(h.wake(7,h.lease)).rejects.toThrow("owner-retired");expect(h.polled()).toBe(0);});
