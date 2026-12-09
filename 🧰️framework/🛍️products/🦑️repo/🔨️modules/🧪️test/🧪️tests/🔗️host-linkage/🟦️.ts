import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { registeredToolExecutableV1 } from "../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import { cargoLibraryIdentifier, rustIdentifiersOf, rustPackageReferenced } from "../../🕸️dependencies/🟨️.mjs";
import { rustSourcesBelow } from "../../🖥️host/🏗️materialization/🟦️.ts";

const repoRoot = resolve(import.meta.dir, "../../../../../../..");
const fixturePath = resolve(import.meta.dir, "../🧫️fixtures/🔗️host-linkage/🔣️.json");
const fixture = JSON.parse(readFileSync(fixturePath, "utf8")) as { vectors: { name: string; sources: string[]; packages: { name: string; library: string }[]; linked: string[] }[] };
const linked = (sources: string[], packages: { name: string; library: string }[]) => packages.filter((entry) => rustPackageReferenced(entry.library, rustIdentifiersOf(sources))).map((entry) => entry.name);

test("a host links exactly the packages its case names", () => {
  for (const vector of fixture.vectors) expect(linked(vector.sources, vector.packages), vector.name).toEqual(vector.linked);
});

test("a Python oracle links the same packages for every vector", () => {
  const result = spawnSync(registeredToolExecutableV1("python"), [resolve(import.meta.dir, "../🧫️fixtures/🔗️host-linkage/🐍️.py"), fixturePath], { encoding: "utf8", timeout: 30000 });
  expect(result.status, result.stderr).toBe(0);
  const rows = result.stdout.trim().split("\n").map((line) => JSON.parse(line) as { name: string; linked: string[] });
  expect(rows.map((row) => [row.name, row.linked])).toEqual(fixture.vectors.map((vector) => [vector.name, vector.linked]));
});

test("a BIM oracle case links its own crates and not the aggregate subject", () => {
  const caseDir = join(repoRoot, "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏗️export-bim-1-ifc");
  expect(existsSync(caseDir)).toBe(true);
  const names = rustIdentifiersOf(rustSourcesBelow(caseDir));
  expect(rustPackageReferenced("semio_s_artifact_bim_model_ifc", names)).toBe(true);
  expect(rustPackageReferenced("semio_s_artifact_bim_model", names)).toBe(false);
});

test("the library identifier comes from the manifest", () => {
  expect(cargoLibraryIdentifier(repoRoot, "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust", "semio-s-artifact-bim-model-bim")).toBe("semio_s_artifact_bim_model_bim");
  expect(cargoLibraryIdentifier(repoRoot, "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/📇️catalogue/📦️packages/🦀️rust", "x")).toBe("semio_s_artifact_norm_en1998_schema_formulas_catalogue");
});
