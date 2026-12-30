/** 📚️ A document the browser library opens starts no folder opening: the last picture gives way as soon as the real windows are drawn, not after its timeout. */
import { describe, expect, it } from "vitest";
import { lastPictureFateV1 } from "../../🟦️.tsx";

describe("the last picture without a folder opening", () => {
  it("is replaced once the real windows stand drawn, and kept until then", () => {
    expect(lastPictureFateV1(null, "a", false, 0, true)).toBe("replace");
    expect(lastPictureFateV1(null, "a", false, 0, false)).toBe("keep");
  });
});
