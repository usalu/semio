/** 👆️ Resolves touch targets by intended geometry and preserves ambiguity.
 * @see ./🥒️.feature */
import { describe, expect, it } from "vitest";
import { touchCandidates } from "../../🔨️modules/🧪️playground/🖼️stage/👆️hit/🟦️.ts";

const candidate = (id: string, left: number, width: number, intended: number) => ({ id, bounds: { left, top: 0, right: left + width, bottom: 44 }, intended: { left, top: 0, right: left + intended, bottom: 20 } });
describe("touch target resolution", () => {
  it("uses a unique intended hit even when enlarged buttons overlap", () => {
    expect(touchCandidates([candidate("top", 10, 44, 5), candidate("under", 0, 44, 20)], 15, 10)).toEqual(["under"]);
  });
  it("keeps ambiguous padding or coincident geometry available in stacking order", () => {
    expect(touchCandidates([candidate("top", 0, 44, 5), candidate("under", 0, 44, 5)], 20, 10)).toEqual(["top", "under"]);
    expect(touchCandidates([candidate("top", 0, 44, 30), candidate("under", 0, 44, 30)], 10, 10)).toEqual(["top", "under"]);
  });
  it("excludes boxes outside the touch point", () => {
    expect(touchCandidates([candidate("one", 0, 44, 5), candidate("two", 60, 44, 5)], 20, 10)).toEqual(["one"]);
  });
});
