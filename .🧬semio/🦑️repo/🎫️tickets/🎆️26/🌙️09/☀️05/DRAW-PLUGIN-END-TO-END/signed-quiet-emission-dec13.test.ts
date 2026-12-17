import {expect,test} from "bun:test";import {makeReconciler} from "./reconcile-test.ts";
test("quiet result emits once after ACK without retiring retained row",async()=>{const h=makeReconciler();await h.run();expect(h.events()).toEqual(["capture","ack","post"]);expect(h.pending()).toBe(1);await h.run();expect(h.events().filter(x=>x==="post")).toHaveLength(1);});
test("stale owner rejects before posting",async()=>{const h=makeReconciler(true);await expect(h.run()).rejects.toThrow("stale");expect(h.events()).not.toContain("post");expect(h.pending()).toBe(1);});

test("occupied action publication still emits the pending notice after ACK",async()=>{const h=makeReconciler(false,true);await h.run();expect(h.events()).toEqual(["capture","ack","post"]);expect(h.pending()).toBe(1);});

test("notice carries the captured session owner, not a local port",async()=>{const h=makeReconciler();await h.run();expect(h.packets()).toEqual([{kind:"browser-actor-typed-download",scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"x",activationGeneration:"3",instanceId:0,notice:[1]}]);});
