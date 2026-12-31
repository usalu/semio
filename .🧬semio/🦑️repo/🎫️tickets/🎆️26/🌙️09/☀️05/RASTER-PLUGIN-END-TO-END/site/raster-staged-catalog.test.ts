import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import Ajv from "ajv";
import { catalogBuildInventoryV1, parseGeneratedCatalogProjectionV1, readStagedPlaygroundCatalogProjectionV1 } from "@semio-tech/plugin-registry/catalog-view";
import { playgroundSessionPublicationV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";
import fixture from "../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🖨️raster/🧩️session-catalog/🧪️tests/🔣️.json";

test("the Raster Vite inventory reads the isolated session publication", async () => {
  const parent = new URL("../🗑️generated/", import.meta.url);
  await mkdir(parent, { recursive: true });
  const directory = await mkdtemp(join(fileURLToPath(parent), "catalog-"));
  try {
    const projection = parseGeneratedCatalogProjectionV1(fixture);
    const published = playgroundSessionPublicationV1(fixture.session.variant, projection);
    const schema = new Ajv().compile({ type: "array", minItems: 1, items: { type: "object" } });
    for (const { path, text } of published.filter(item => item.path.endsWith(".json"))) {
      expect(schema(JSON.parse(text))).toBe(true);
      await writeFile(join(directory, path), text);
    }
    const inventory = catalogBuildInventoryV1(readStagedPlaygroundCatalogProjectionV1(directory));
    expect(inventory.plugins.map(row => row.pluginId)).toEqual(["raster"]);
    expect(inventory.playgrounds.map(row => row.app)).toEqual([fixture.app]);
    await writeFile(join(directory, "🎠️playgrounds.json"), "{}");
    expect(() => readStagedPlaygroundCatalogProjectionV1(directory)).toThrow();
  } finally {
    await rm(directory, { recursive: true });
  }
});
