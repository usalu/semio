import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { componentSnapshotFactoryReleasePlanV1, componentSnapshotPlanV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts";
import { componentStageTargetV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts";
import { readPhysicalCargoManifestV1, readReleaseFactoryShardRosterV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🧩️factory-shards/🟦️.ts";
import { runtimeParseTomlV1 } from "../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../..");
const pdf = "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf";
const owner = pdf + "/🧩️component/📦️packages/🦀️rust/Cargo.toml";

test("the PDF factory deployment matches the authored descriptor and selects physical Cargo stages", () => {
  const declaration = readReleaseFactoryShardRosterV1(readPhysicalCargoManifestV1(root, owner, runtimeParseTomlV1));
  expect(declaration).toBeDefined();
  if (!declaration) throw Error("The authored PDF factory deployment is missing");
  const descriptor = JSON.parse(readFileSync(join(root, pdf, "🧩️component", "🔣️.json"), "utf8"));
  const db = new Database(":memory:");
  try {
    const appsByComponent = db.query(`select json_extract(component.value, '$.id') as component, app.value as app
      from json_each(?1, '$.components') component, json_each(component.value, '$.apps') app
      order by component, app`);
    const deployed = { components: declaration.shards.map(({ component, apps }) => ({ id: component, apps })) };
    expect(appsByComponent.all(JSON.stringify(deployed))).toEqual(appsByComponent.all(JSON.stringify(descriptor)));
  } finally { db.close(); }
  expect(declaration.codecOwner).toBe("semio-hub-stdio-pdf-1-7-editors");
  expect(declaration.creationTarget).toEqual({ appId: "s.stdio.pdf@1.7/*#editor", artifactKind: "s.stdio.pdf", artifactSchema: "stdio.pdf.1.7" });
  const expected = declaration.shards.map(shard => shard.package).sort();
  for (const shard of declaration.shards) {
    const target = componentStageTargetV1(root, shard.manifest);
    expect([target.packageName, target.pluginId, target.directoryName]).toEqual([shard.package, "stdio-pdf", undefined]);
  }
  const selected = new Set(["stdio-pdf"]);
  const names = (plan: ReturnType<typeof componentSnapshotPlanV1>) => plan.passes.flatMap(pass => pass.packages.map(pkg => pkg.name)).sort();
  expect(names(componentSnapshotPlanV1(root, root, selected, "prototype"))).toEqual(expected);
  expect(names(componentSnapshotFactoryReleasePlanV1(root, root, selected))).toEqual(expected);
  const ordinary = new Set([...selected, "neutral-host-fixture"]);
  expect(names(componentSnapshotPlanV1(root, root, ordinary, "release"))).toEqual([
    "semio-hub-stdio-pdf-component", "semio-plugin-host-test-component",
  ]);
});
