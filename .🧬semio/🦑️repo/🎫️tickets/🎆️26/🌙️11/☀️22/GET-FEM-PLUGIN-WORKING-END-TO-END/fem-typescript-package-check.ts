import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { runtimeBundleV1 } from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🔬️source/🟦️.ts";
import { buildModePolicy } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { emitTypeScriptDeclarations } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🟦️typescript/🧬️declarations/🟦️.ts";
import { readTypeScriptPackageProducerV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🟦️typescript/🔗️binding/🏭️producer/🟦️.ts";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const storage = join(import.meta.dir, "🗑️generated", "fem-ts-package-check");
const policy = buildModePolicy("prototype");
const read = (file: string) => readFileSync(file, "utf8");

for (const [dimension, artifact] of [["2d", "◻️2d"], ["3d", "🧊️3d"]]) {
  const root = join(workspace, "✏️s/🔌️plugins/🏗️fem/🗿️artifacts", artifact, "📦️packages/🟦️typescript");
  const producer = readTypeScriptPackageProducerV1(root, workspace, read);
  assert(producer, `Missing ${dimension} package producer`);

  const bundled = await runtimeBundleV1({
    entrypoints: [producer.source],
    target: "runtime",
    format: "esm",
    treeShaking: policy.optimize,
    minify: policy.optimize,
    sourcemap: policy.sourceMap ? "external" : "none",
    naming: "🟦️.js",
    plugins: [{
      name: "fem-test-sql-text",
      setup(build) {
        build.onLoad({ filter: /\.sql$/u, namespace: "file" }, args => ({ contents: read(args.path), loader: "text" }));
      },
    }],
  });
  assert(bundled.success, bundled.logs.map(entry => entry.message).join("\n"));
  const entry = bundled.outputs.find(file => file.kind === "entry-point");
  assert(entry, `Missing ${dimension} bundle entry`);

  const directory = join(storage, dimension);
  mkdirSync(directory, { recursive: true });
  const javascript = join(directory, "🟦️.js");
  writeFileSync(javascript, await entry.text());
  const declarations = emitTypeScriptDeclarations(producer.source, workspace);
  assert(declarations.has("🟦️.d.ts"), `Missing ${dimension} declaration entry`);
  for (const [name, content] of declarations) {
    const file = join(directory, name);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, content);
  }
  const loaded = await import(pathToFileURL(javascript).href);
  assert(Object.keys(loaded).length > 0, `Missing ${dimension} exports`);
  console.log(`${dimension} bundle imported with ${Object.keys(loaded).length} exports and ${declarations.size} declaration files`);
}
