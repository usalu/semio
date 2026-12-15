/** 🪟️ Window refresh retains pending bodies and reloads only changed store snapshots. */
import { type BuiltNode, pendingWindowUiNode } from "@semio-tech/framework";
import { describe, expect, it } from "vitest";
import { createBuiltNodeStoreCacheV1, windowUiBodiesV1 } from "./🟦️.ts";

const body = (text: string, activity: BuiltNode["activity"] = "idle"): BuiltNode => ({ ...pendingWindowUiNode(), activity, component: { type: "text", value: text, emphasize: null } as BuiltNode["component"] });

describe("window body publication", () => {
  it("retains pending bodies and preserves identity for unchanged content", () => {
    const first = body("one");
    const current = windowUiBodiesV1({}, [["w", first]]);
    expect(windowUiBodiesV1(current, [["w", undefined]])).toBe(current);
    expect(windowUiBodiesV1(current, [["w", body("one")]])).toBe(current);
    const added = windowUiBodiesV1(current, [["w", undefined], ["v", undefined]]);
    expect(added.w).toBe(first);
    expect(added.v).toBeDefined();
    const removed = windowUiBodiesV1(added, [["w", undefined]]);
    expect(Object.keys(removed)).toEqual(["w"]);
    expect(removed.w).toBe(first);
  });

  it("notifies only the store whose body changed", () => {
    const cache = createBuiltNodeStoreCacheV1();
    let bodies = windowUiBodiesV1({}, [["a", body("one")], ["b", body("one")]]);
    const a = cache.storeFor("window:a", bodies.a!);
    const b = cache.storeFor("window:b", bodies.b!);
    let aChanges = 0, bChanges = 0;
    const offA = a.subscribeRevision(() => aChanges++);
    const offB = b.subscribeRevision(() => bChanges++);
    const unchanged = windowUiBodiesV1(bodies, [["a", body("one")], ["b", undefined]]);
    expect(unchanged).toBe(bodies);
    cache.storeFor("window:a", unchanged.a!);
    cache.storeFor("window:b", unchanged.b!);
    cache.flushPendingReloads();
    expect([aChanges, bChanges]).toEqual([0, 0]);
    bodies = windowUiBodiesV1(bodies, [["a", body("two", "busy")], ["b", undefined]]);
    expect(bodies.a!.activity).toBe("busy");
    cache.storeFor("window:a", bodies.a!);
    cache.storeFor("window:b", bodies.b!);
    expect([aChanges, bChanges]).toEqual([0, 0]);
    cache.flushPendingReloads();
    expect([aChanges, bChanges]).toEqual([1, 0]);
    expect(cache.storeOf("window:a")).toBe(a);
    offA(); offB();
  });
});
