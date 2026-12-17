/** 🪟️ Window refresh retains pending bodies and reloads only changed store snapshots. */
import { type BuiltNode, pendingWindowUiNode } from "@semio-tech/framework";
import { describe, expect, it } from "vitest";
import { createBuiltNodeStoreCacheV1, publishWindowBodiesV1 } from "./🟦️.ts";

const body = (text: string, activity: BuiltNode["activity"] = "idle"): BuiltNode => ({ ...pendingWindowUiNode(), activity, component: { type: "text", value: text, emphasize: null } as BuiltNode["component"] });

describe("window body publication", () => {
  it("retains pending bodies and preserves identity for unchanged content", () => {
    const cache = createBuiltNodeStoreCacheV1();
    const first = Object.fromEntries(publishWindowBodiesV1(cache, [["w", body("one")]]));
    const pending = Object.fromEntries(publishWindowBodiesV1(cache, [["w", undefined], ["v", undefined]]));
    expect(pending.w!.store).toBe(first.w!.store);
    expect(pending.w!.activity).toBe("idle");
    expect(pending.v!.store.getState().root).not.toBeNull();
    expect(publishWindowBodiesV1(cache, [["w", undefined]]).map(([id]) => id)).toEqual(["w"]);
  });

  it("notifies only the store whose body changed", () => {
    const cache = createBuiltNodeStoreCacheV1();
    const initial = Object.fromEntries(publishWindowBodiesV1(cache, [["a", body("one")], ["b", body("one")]]));
    const a = initial.a!.store;
    const b = initial.b!.store;
    let aChanges = 0, bChanges = 0;
    const offA = a.subscribeRevision(() => aChanges++);
    const offB = b.subscribeRevision(() => bChanges++);
    const unchanged = Object.fromEntries(publishWindowBodiesV1(cache, [["a", body("one")], ["b", undefined]]));
    expect(unchanged.a!.store).toBe(a);
    expect([aChanges, bChanges]).toEqual([0, 0]);
    const changed = Object.fromEntries(publishWindowBodiesV1(cache, [["a", body("two", "working")], ["b", undefined]]));
    expect(changed.a!.activity).toBe("working");
    expect([aChanges, bChanges]).toEqual([1, 0]);
    expect(cache.storeOf("window:a")).toBe(a);
    offA(); offB();
  });
});
