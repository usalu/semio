import { describe, expect, it } from "bun:test";
import { archivePollPauseMsV1 } from "../../🟦️.ts";

describe("the pace of a document load", () => {
  it("asks again at once while the load advances and waits while it does not", () => {
    expect([true, false].map(archivePollPauseMsV1)).toEqual([0, 32]);
  });
});
