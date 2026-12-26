/** 🫵️ A double click picks one object out of its group; a running tool keeps the double click, and other things have no members. */
import { describe, expect, it } from "vitest";
import { world3dMarqueeAnsweredV1, world3dMemberPickV1 } from "../../🖱️interaction-domain-args/🟦️.ts";

describe("member pick", () => {
  it("narrows an object to itself unless something else owns the pointer", () => {
    expect(world3dMemberPickV1({ granularity: "object", id: "box" }, false)).toEqual({ granularity: "member", id: "box" });
    expect([world3dMemberPickV1({ granularity: "object", id: "box" }, true), world3dMemberPickV1({ granularity: "face", id: "f" }, false), world3dMemberPickV1(null, false)]).toEqual([null, null, null]);
  });

  it("takes any new selection as the answer to a marquee, a larger one too", () => {
    expect(world3dMarqueeAnsweredV1({ ids: ["a"] }, { ids: ["a"] })).toBe(false);
    expect(world3dMarqueeAnsweredV1({ ids: [] }, { ids: ["a", "b", "c"] })).toBe(true);
  });
});
