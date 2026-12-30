import { expect, test } from "bun:test";
import { checkLowpolyLinkage } from "./lowpoly-linkage.ts";

test("the Lowpoly React distribution links without missing workspace files or exports", async () => {
    const result = await checkLowpolyLinkage();
    expect(result.modules).toBeGreaterThan(1);
    expect(result.problems).toEqual([]);
}, 95_000);
