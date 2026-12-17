import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { rootDevPlaygroundFreshCapabilitiesV1 } from "../🟦️.ts";
import cases from "./serve-existing.json";

test("serve-existing issues only the original playground launch without generating a catalog", async () => {
  const root = resolve(import.meta.dirname, "../../../../../../../../..");
  for (const { argv } of cases) {
    const capabilities = await rootDevPlaygroundFreshCapabilitiesV1(root, argv, {
      SEMIO_PLUGIN_CATALOG: resolve(import.meta.dirname, "missing-serve-existing-catalog.json"),
    });
    expect(capabilities?.launches).toEqual([["repo", ...argv]]);
    expect(capabilities?.buildMode).toBe("prototype");
  }
});
