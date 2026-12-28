import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { componentStageTargetV1 } from "../🟦️.ts";
import { parseDevVariantPluginV1 } from "../../../../🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";

const stdio = "🌎️hub/🧩️compositions/🗄️stdio";

for (const row of [
  { variant: "📕️stdio-xlsx", index: 0, owner: "XLSX Stdio Office", production: `${stdio}/🧩️extensions/💼️office/🧩️component` },
  { variant: "🧊️stdio-gltf", index: 0, owner: "glTF Stdio Mesh", production: `${stdio}/🧩️extensions/🔺️mesh/🧩️component` },
  { variant: "🧊️stdio-gltf", index: 1, owner: "glTF Stdio", production: `${stdio}/🧩️component` },
]) test(`the ${row.owner} development declaration selects an undiscovered component of the same owner`, () => {
  const root = resolve(import.meta.dir, "../../../../../../../..");
  const contribution = JSON.parse(readFileSync(join(root, `✏️s/🧑‍💻dev/🎭️variants/${row.variant}/🧬️schema/🔣️.json`), "utf8"));
  const declaration = parseDevVariantPluginV1(contribution.components.plugins[row.index]);
  const productionManifest = `${row.production}/📦️packages/🦀️rust/Cargo.toml`;
  const production = componentStageTargetV1(root, productionManifest);
  expect(production.packageName).toBe(declaration.productionPackage);
  expect(() => componentStageTargetV1(root, declaration.manifest)).toThrow("Missing authored component kind");
  expect(() => componentStageTargetV1(root, productionManifest, declaration)).toThrow("Exact captured variant manifest required");

  const alternate = componentStageTargetV1(root, declaration.manifest, declaration);
  expect(alternate).toMatchObject({
    pluginId: production.pluginId,
    packageId: production.packageId,
    role: production.role,
    packageName: declaration.alternatePackage,
    wasmOut: declaration.outputName,
    manifestPath: join(root, declaration.manifest),
    crateRoot: dirname(join(root, declaration.manifest)),
  });
  expect(() => componentStageTargetV1(root, declaration.manifest, { ...declaration, productionPackage: "wrong" })).toThrow("Exact production component owner required");
});
