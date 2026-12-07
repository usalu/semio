/** 🔗 Detects Layout scene API and inspection dependency regressions before component code generation. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const root = resolve(process.argv[2] ?? ".");
const layout = join(root, "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any");
const callers = [
  "👁️viewer/🎭️modes/👁️view/🪟️windows/👁️preview/🦀️.rs",
  "✏️editor/⚙️engine/🖼️render-work/🦀️.rs",
  "✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs",
  "✏️editor/🎭️modes/✏️edit/🪟️windows/📐️blueprint/🦀️.rs",
];
const issues = [];
for (const path of callers) {
  const text = readFileSync(join(layout, path), "utf8");
  const calls = [...text.matchAll(/\bsemio_plugin::scene_surface\s*\(\s*\w+\s*,\s*([^,]+),/g)];
  if (calls.length !== 1 || !/^(?:semio_plugin::app|semio_ui_contract)::SurfaceKind::Canvas2d$/.test(calls[0][1].trim())) {
    issues.push(path + " must pass the Canvas2d scene API type to scene_surface");
  }
}

const engine = "semio-s-artifact-layout-layout-engine";
const panels = join(layout, "✏️editor/📌️panels/📦️packages/🦀️rust/Cargo.toml");
const manifest = path => Bun.TOML.parse(readFileSync(path, "utf8"));
const dependency = manifest(panels).dependencies?.[engine];
if (!dependency?.path || manifest(resolve(dirname(panels), dependency.path, "Cargo.toml")).package?.name !== engine) {
  issues.push("Layout Editor Panels must directly depend on Layout Engine");
}

const packageJsonName = "semio-s-artifact-layout-layout-engine-json";
const packagePrimitivesName = "semio-s-artifact-layout-layout-engine-export-primitives";
const exportSources = join(layout, "✏️editor/📤️export-tool-job/📦️packages/🦀️rust/Cargo.toml");
const packageJson = join(layout, "✏️editor/⚙️engine/📤️export/🔣️json/📦️packages/🦀️rust/Cargo.toml");
try {
  const codec = manifest(packageJson);
  const workspace = resolve(dirname(packageJson), codec.package.workspace);
  const dependencies = manifest(join(workspace, "Cargo.toml")).workspace.dependencies;
  const primitive = manifest(join(workspace, dependencies[packagePrimitivesName].path, "Cargo.toml"));
  assert.equal(primitive.package.name, packagePrimitivesName, "ZIP workspace alias");
  assert.equal(codec.package.name, packageJsonName, "manifest codec package");
  assert.equal(codec.dependencies[packagePrimitivesName].workspace, true, "manifest codec requires ZIP member receipts");
  assert.equal(manifest(exportSources).dependencies[packagePrimitivesName].workspace, true, "asset source requires ZIP output");
  assert.ok(!primitive.dependencies?.[packageJsonName], "ZIP primitives must remain independent of JSON");
} catch (error) {
  issues.push("Layout Package dependency edge: " + error.message);
}

const dslIndex = "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index";
const store = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store";
const readJson = path => JSON.parse(readFileSync(path, "utf8"));
const mutationNames = [
  "commit-space-checkpoint",
  "create-space-alternative",
  "remove-space-alternative",
  "remove-space-checkpoint",
];
try {
  const index = readJson(join(root, dslIndex, store + ".json"));
  assert.equal(index.schema, "semio.dsl.mutation-schema-document-index-shard/v1");
  assert.equal(index.root, store);
  for (const name of mutationNames) {
    const id = "https://json.schemas.assets.semio-tech.com/os/store/mutation/" + name + "/schema.json";
    const path = index.documents[id];
    assert.ok(typeof path === "string" && path.startsWith(store + "/") && !path.split("/").includes(".."), name);
    assert.equal(readJson(join(root, path)).$id, id, name);
  }
} catch (error) {
  issues.push("Store MutationLeaf schema index: " + error.message);
}

const kernel = "🧰️framework/🔨️modules/🎠️kernel";
let noticeCount = 0;
try {
  const history = readFileSync(join(root, kernel, "📜️history/🦀️.rs"), "utf8");
  const declaration = /^pub const FRAMEWORK_FAULT_NOTICE_LABELS: &?\[\(&str, &str, &str\)(?:; (\d+))?\] = &?\[\n([\s\S]*?)^\];/m.exec(history);
  assert.ok(declaration, "missing Rust notice table");
  const rows = declaration[2].trimEnd().split("\n").map(line => JSON.parse("[" + line.trim().slice(1, -2) + "]"));
  if (declaration[1]) assert.equal(Number(declaration[1]), rows.length, "declared notice-table length");
  const fixture = readJson(join(root, kernel, "🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json"));
  assert.deepEqual(rows, fixture.notices.map(({ code, en, de }) => [code, en, de]));
  noticeCount = rows.length;
} catch (error) {
  issues.push("Framework notice table: " + error.message);
}

assert.deepEqual(issues, []);
console.log(JSON.stringify({ root, sceneCallers: callers.length, inspectionEngineDependency: true, packageZipReceiptDependency: true, storeMutations: mutationNames.length, noticeCount }));
