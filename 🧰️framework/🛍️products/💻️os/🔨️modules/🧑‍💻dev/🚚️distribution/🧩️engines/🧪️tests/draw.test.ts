import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { loadDevContribution } from "../../../🧩️contribution/📥️loading/🟦️.ts";
import { frameworkOsViteArtifactPathsV1 } from "../../../🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { frameworkOsEngineDeliveriesV1 } from "../../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { distributionArtifactInputsV1, distributionGraphEngineSelectionV1 } from "../🟦️.ts";

test("the Draw site ships its renderer engines without unrelated app engines", () => {
  const contribution = loadDevContribution(process.cwd(), {
    devContribution: "✏️s/🧑‍💻dev/🎭️variants/🖍️draw/🧬️schema/🔣️.json",
  })!;
  const site = JSON.parse(readFileSync(contribution.site!, "utf8"));
  const root = "/products";
  const { environment } = distributionGraphEngineSelectionV1(site);
  const requested = new Set(distributionArtifactInputsV1(root, "release", environment).map(input => input.path));
  const engines = frameworkOsEngineDeliveriesV1(root, { version: 1, mode: "release", facet: "distribution" });
  const database = new Database(":memory:");
  try {
    const requiresEngine = database.query("select ?1 in ('surface', 'editor', 'graph') as required");
    for (const engine of engines) {
      const expected = requiresEngine.get(engine.id) as { required: number };
      expect(requested.has(engine.request.path), engine.id).toBe(Boolean(expected.required));
    }
    expect(requested.has(frameworkOsViteArtifactPathsV1(root, "release").flow)).toBe(false);
  } finally {
    database.close();
  }
});
