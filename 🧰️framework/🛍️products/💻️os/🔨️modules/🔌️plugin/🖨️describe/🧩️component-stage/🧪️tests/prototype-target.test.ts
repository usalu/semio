import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { componentStageTargetV1 } from "../🟦️.ts";
import { parseDevPrototypeComponentV1 } from "../../../../🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";

test("the XLSX development declaration selects an undiscovered component of the same Stdio Office owner", () => {
  const root = resolve(import.meta.dir, "../../../../../../../..");
  const contribution = JSON.parse(readFileSync(join(root, "✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🧬️schema/🔣️.json"), "utf8"));
  const declaration = parseDevPrototypeComponentV1(contribution.prototypeComponent);
  const productionManifest = "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component/📦️packages/🦀️rust/Cargo.toml";
  const production = componentStageTargetV1(root, productionManifest);
  expect(production.packageName).toBe(declaration.productionPackage);
  expect(() => componentStageTargetV1(root, declaration.manifest)).toThrow("Missing authored component kind");
  expect(() => componentStageTargetV1(root, productionManifest, declaration)).toThrow("Exact captured prototype manifest required");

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
