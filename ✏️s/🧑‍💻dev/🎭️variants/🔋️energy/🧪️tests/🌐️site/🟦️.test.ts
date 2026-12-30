import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import Ajv from "ajv";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { distributionArtifactInputsV1, distributionGraphEngineSelectionV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts";
import { frameworkOsViteArtifactPathsV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { frameworkOsDistributionEngineOwnersV1, frameworkOsEngineDeliveriesV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };
import schema from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };

test("Energy declares a valid local static site with authored images", () => {
  const workspace = resolve(import.meta.dir, "../../../../../..");
  expect(contribution.site).toBe(fixture.site);
  expect(contribution.releaseViteConfig).toBe(fixture.releaseViteConfig);
  expect(existsSync(resolve(workspace, contribution.releaseViteConfig))).toBe(true);
  const site = JSON.parse(readFileSync(resolve(workspace, contribution.site), "utf8"));
  expect(site.staticLocalStorage).toBe(fixture.staticLocalStorage);
  expect(site.editors.map((editor: { variant: string }) => editor.variant)).toEqual([fixture.variant]);
  for (const language of fixture.languages) {
    expect(site.title[language]).toBeTruthy();
    expect(site.purpose[language]).toBeTruthy();
    expect(site.editors[0].name[language]).toBeTruthy();
    expect(site.editors[0].purpose[language]).toBeTruthy();
  }
  for (const image of [site.icon, site.editors[0].picture]) expect(existsSync(resolve(workspace, dirname(contribution.site), image))).toBe(true);
  expect(validateJsonSchemaSubset(schema, site)).toEqual([]);
  expect(new Ajv({ strict: false }).validate(schema, site)).toBe(true);
});

test("Energy release requests only its declared optional engines", () => {
  const workspace = resolve(import.meta.dir, "../../../../../.."), products = resolve(workspace, ".cache/b/p/m");
  const site = JSON.parse(readFileSync(resolve(workspace, contribution.site), "utf8"));
  const selection = distributionGraphEngineSelectionV1(site);
  const deliveries = frameworkOsEngineDeliveriesV1(products, { version: 1, mode: "release", facet: "renderer" });
  const owners = frameworkOsDistributionEngineOwnersV1(contribution.browserSessionFactories, selection.selected);
  const inputs = distributionArtifactInputsV1(products, "release", selection.environment, contribution.browserSessionFactories);
  expect(selection.selected).toEqual(fixture.engines);
  expect(deliveries.filter(engine => owners.includes(engine.sourceOwner)).map(engine => engine.id)).toEqual(fixture.engines);
  expect(deliveries.filter(engine => inputs.some(input => input.path === engine.request.path)).map(engine => engine.id)).toEqual(fixture.engines);
  expect(inputs.map(input => input.path)).not.toContain(frameworkOsViteArtifactPathsV1(products, "release").flow);
  const database = new Database(":memory:");
  try {
    const planned = database.query("SELECT value AS id FROM json_each(?1) WHERE value IN (SELECT value FROM json_each(?2)) ORDER BY key")
      .all(JSON.stringify(deliveries.map(engine => engine.id)), JSON.stringify(site.engines)) as {id: string}[];
    expect(planned.map(row => row.id)).toEqual(fixture.engines);
  } finally { database.close(); }
});
