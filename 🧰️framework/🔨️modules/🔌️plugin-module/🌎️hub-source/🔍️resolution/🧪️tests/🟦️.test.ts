import { expect, test } from "bun:test";
import { hubCatalogClosureV1, hubProgramReuseMatchesV1 } from "../🟦️.ts";
import { hubProgramReuseMatchesV1 as publicReuseMatches } from "@semio-tech/framework/plugin-module/hub-source/resolution";
import type { TrustedPluginModuleIndexV1 } from "../../../🟦️.ts";
import cases from "./closure-cases.json";
import reuseCases from "./reuse-cases.json";

test("the catalog closure refuses ambiguous ownership", () => {
  for (const row of cases) {
    const index = { schema: "semio.test.catalog", generationId: "fixture-generation", modules: row.modules } as unknown as TrustedPluginModuleIndexV1;
    const closure = hubCatalogClosureV1(index, row.root);
    expect(closure?.map((entry) => entry.pluginId) ?? null, row.id).toEqual(row.expected);
  }
});


test("hub program reuse requires its exact generation and peer closure", () => {
  expect(publicReuseMatches).toBe(hubProgramReuseMatchesV1);
  const rows = reuseCases as unknown as Array<{ id: string; loaded: Parameters<typeof hubProgramReuseMatchesV1>[0]; requested: Parameters<typeof hubProgramReuseMatchesV1>[1]; reuse: boolean }>;
  for (const row of rows) expect(hubProgramReuseMatchesV1(row.loaded, row.requested), row.id).toBe(row.reuse);
});
