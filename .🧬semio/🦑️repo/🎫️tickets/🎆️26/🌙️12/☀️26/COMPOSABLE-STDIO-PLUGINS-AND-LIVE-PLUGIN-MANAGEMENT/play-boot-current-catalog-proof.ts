import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { specificCatalogPublicationV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts";
import { renderCatalogFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts";
import { GENERATED_CATALOG_PROJECTION, readPublishedCatalogSnapshotV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { readmitPlaygroundClosureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🩹️readmission/🟦️.ts";
import { playgroundClosureRootsV1, runtimeComponentClosure } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs";

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const publication = specificCatalogPublicationV1(path => readFileSync(resolve(workspace, path), "utf8"));
const { files } = renderCatalogFiles(workspace, undefined, "exclude", publication);
const generated = fileURLToPath(new URL("🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const staging = await mkdtemp(join(generated, "boot-s-"));
try {
  await Bun.write(join(staging, GENERATED_CATALOG_PROJECTION), files[GENERATED_CATALOG_PROJECTION]!);
  const snapshot = readPublishedCatalogSnapshotV1(staging);
  const playground = snapshot.catalogPlaygrounds.find(row => row.variant === "s");
  assert(playground && playground.pluginId === "space");
  const boot = runtimeComponentClosure(snapshot.sources, playgroundClosureRootsV1(playground, "boot"));
  const full = runtimeComponentClosure(snapshot.sources, playgroundClosureRootsV1(playground, "full"));
  assert(full.length > boot.length, "The workspace must include optional components outside s boot");
  const bootIds = new Set(boot);
  const diagnostics = snapshot.diagnostics.filter(row => bootIds.has(row.pluginId));
  const eligible = diagnostics.filter(row => row.code === "stale-channel" || row.code === "invalid-descriptor" && row.detail === "descriptor file is missing");
  assert.equal(eligible.length, diagnostics.length, "The selected boot descriptors must be eligible for readmission");
  const expected = [...new Set(eligible.map(row => row.pluginId))].sort();
  const unrelated = snapshot.diagnostics.filter(row => !bootIds.has(row.pluginId));
  assert(unrelated.length > 0, "The workspace must have withheld optional components");
  process.env.SEMIO_PLUGIN_CATALOG = staging;
  let observed: readonly string[] = [];
  const stop = new Error("stop before invoking a component compiler");
  try {
    await readmitPlaygroundClosureV1(workspace, staging, "s", "boot", {
      async describe(ids) { observed = [...ids]; throw stop; },
      async regenerate() { throw Error("The observation never regenerates the checkout"); },
    });
  } catch (error) {
    if (error !== stop) throw error;
  }
  assert.deepEqual([...observed].sort(), expected, "The real descriptor rebuild path must select only s boot prerequisites");
  console.log(JSON.stringify({ boot, bootReadmission: observed, untouchedOptionalDiagnostics: unrelated.length, fullRoster: full.length }));
} finally {
  await rm(staging, { recursive: true, force: true });
}
