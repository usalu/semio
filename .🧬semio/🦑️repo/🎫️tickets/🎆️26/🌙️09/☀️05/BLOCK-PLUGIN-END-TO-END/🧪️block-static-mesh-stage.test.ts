import { expect, test } from "bun:test";
import { readFileSync, rmSync, statSync, mkdirSync, mkdtempSync } from "node:fs";
import { join, resolve } from "node:path";
import { createAssetBuildPluginsV1, resolveAssetDeliveryModeV1 } from "../../../../../../../🧰️framework/🔨️modules/🖼️assets/🔍️resolver/🧭️dispatch/🟦️.ts";
import { parseMeshDeliveryCatalog } from "../../../../../../../🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🥽️mesh/🟦️.ts";
import { MESH_COLLECTION_ASSET_PROVIDER_V1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🟦️.ts";
import { listBuildOutputV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

test("the real Block 2D asset hook copies every route into the static build inventory", async () => {
  const root = process.cwd(), inventory = JSON.parse(readFileSync("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json", "utf8"));
  const row = inventory.find((value: any) => value.variant === "block2d");
  const declaration = row.assets.find((value: any) => value.kind === "mesh-collection");
  expect(declaration.route).toBe("/mesh");
  const read = (path: string) => JSON.parse(readFileSync(resolve(root, path), "utf8"));
  const meshes = parseMeshDeliveryCatalog(read(declaration.catalog), read);
  const generated = join(import.meta.dir, "🗑️generated"); mkdirSync(generated, { recursive: true });
  const output = mkdtempSync(join(generated, "m-"));
  const plugins = createAssetBuildPluginsV1(root, [declaration], [MESH_COLLECTION_ASSET_PROVIDER_V1], resolveAssetDeliveryModeV1(undefined));
  const stage = plugins.find((plugin: any) => plugin.name === "mesh-collection-build/mesh") as any;
  expect(stage).toBeDefined();
  try {
  expect(meshes.every(entry => join(output, "mesh", entry.path).length <= 256)).toBe(true);
    stage.configResolved({ root: output, build: { outDir: ".", write: true } });
    stage.closeBundle();
    const listed = await listBuildOutputV1(output), names = new Set(listed.map((entry: any) => entry.path));
    for (const entry of meshes) {
      expect(names.has(`mesh/${entry.path}`)).toBe(true);
      expect(readFileSync(join(output, "mesh", entry.path)).equals(readFileSync(resolve(root, entry.source)))).toBe(true);
    }
    const forest = meshes.find(entry => entry.url === "/mesh/🧊️hexagonal-cut-concrete-forest-left.glb");
    expect(forest?.path).toBe("🏚️abbau-aufbau/👈️hexagonal-cut-concrete-forest-left.glb");
    const bytes = meshes.reduce((sum, entry) => sum + statSync(resolve(root, entry.source)).size, 0);
    console.log(JSON.stringify({ meshCount: meshes.length, bytes, forestDelivery: `/mesh/${forest!.path}` }));
  } finally { rmSync(output, { recursive: true, force: true }); }
});
