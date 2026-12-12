import { describe, expect, it } from "vitest";
import { beginTreeWalkV1, createTreeRowReuseV1, endTreeWalkV1, reuseTreeRowV1 } from "./🟦️.ts";

describe("♻️ tree row reuse", () => {
  const walk = (reuse: ReturnType<typeof createTreeRowReuseV1>, scope: readonly unknown[], rows: readonly (readonly [string, readonly unknown[]])[]) => {
    beginTreeWalkV1(reuse, scope);
    const out = rows.map(([id, signature]) => reuseTreeRowV1(reuse, id, signature, () => ({ id })));
    endTreeWalkV1(reuse);
    return out;
  };
  const a = {}, b = {}, b2 = {};
  it("hands back the same object for an unchanged signature and rebuilds only the changed row", () => {
    const reuse = createTreeRowReuseV1();
    const first = walk(reuse, [1], [["a", [a]], ["b", [b]]]);
    const second = walk(reuse, [1], [["a", [a]], ["b", [b2]]]);
    expect(second[0]).toBe(first[0]);
    expect(second[1]).not.toBe(first[1]);
    expect([reuse.hits, reuse.misses]).toEqual([1, 1]);
  });
  it("drops rows and translation entries a walk did not visit", () => {
    const reuse = createTreeRowReuseV1();
    walk(reuse, [1], [["a", [a]], ["b", [b]]]);
    reuse.keysByDomId.set("b", "kb");
    reuse.pickTargets.set("b", { key: "kb", granularity: "g" });
    walk(reuse, [1], [["a", [a]]]);
    expect([...reuse.rows.keys()]).toEqual(["a"]);
    expect(reuse.keysByDomId.has("b")).toBe(false);
    expect(reuse.pickTargets.has("b")).toBe(false);
  });
  it("retires everything when the scope changes", () => {
    const reuse = createTreeRowReuseV1();
    const first = walk(reuse, [1], [["a", [a]]]);
    const second = walk(reuse, [2], [["a", [a]]]);
    expect(second[0]).not.toBe(first[0]);
  });
});
