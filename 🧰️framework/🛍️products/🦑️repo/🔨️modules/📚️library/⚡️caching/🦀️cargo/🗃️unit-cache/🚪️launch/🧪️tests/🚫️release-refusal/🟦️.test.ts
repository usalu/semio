import { expect, test } from "bun:test";
import rows from "./🔣️.json" with { type: "json" };
import { requireReleaseUnitCacheV1 } from "../../🟦️.ts";

test("only a release build ends when the unit cache cannot be used", () => {
  for (const row of rows) {
    const call = () => requireReleaseUnitCacheV1({ SEMIO_BUILD_MODE: row.mode ?? undefined }, "cache off");
    if (row.refused) expect(call, row.name).toThrow("cache off");
    else expect(call, row.name).not.toThrow();
  }
});
