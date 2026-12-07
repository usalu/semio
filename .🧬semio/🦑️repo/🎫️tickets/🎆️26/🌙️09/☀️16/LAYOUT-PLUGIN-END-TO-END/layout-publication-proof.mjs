/** 🔏️ Binds the served Layout module to the published source and browser receipts. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { closeSync, openSync, readFileSync, readSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const sha = (bytes) => createHash("sha256").update(bytes).digest("hex");
export function fileSha256(path, bytes = Buffer.allocUnsafe(1024 * 1024)) {
  const hash = createHash("sha256");
  const file = openSync(path, "r");
  try {
    let count;
    while ((count = readSync(file, bytes, 0, bytes.length, null)) > 0) {
      hash.update(bytes.subarray(0, count));
    }
    return hash.digest("hex");
  } finally {
    closeSync(file);
  }
}

const product = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any";
const selectionSources = [
  "✏️editor/🧱️create-layout-app/🦀️.rs",
  "✏️editor/🕹️layout-play-app/🦀️.rs",
  "✏️editor/📋️ui-values-and-context-menus/🦀️.rs",
];
const ownershipSources = [
  ...selectionSources,
  "✏️editor/🧵️retained-command-factories/🦀️.rs",
  "✏️editor/📤️export-tool-job/🧵️retained/🦀️.rs",
  "✏️editor/🖼️canvas/🦀️.rs",
  "👁️viewer/🦀️.rs",
  "👁️viewer/🎭️modes/👁️view/🪟️windows/👁️preview/🦀️.rs",
  "👁️viewer/🎭️modes/👁️view/🪟️windows/👁️preview/🎚️config/🦀️.rs"
];
const fidelitySources = [
  "✏️editor/📋️clipboard/🦀️.rs",
  "🧬️schema/🦀️.rs",
  "✏️editor/⚙️engine/🎬️scene/🧩️assemble-display-list/🦀️.rs",
  "✏️editor/⚙️engine/🎬️scene/🎨️display-list-and-hit-testing/🦀️.rs",
  "✏️editor/⚙️engine/🎬️scene/🖼️canvas-layers/🦀️.rs",
  "✏️editor/⚙️engine/🖼️render-work/🦀️.rs",
  "✏️editor/⚙️engine/🖼️render-work/🖼️drawing/🦀️.rs",
  "✏️editor/📌️panels/📦️packages/🦀️rust/Cargo.toml",
  "✏️editor/📌️panels/🔍️inspection/🦀️.rs",
  "✏️editor/📌️panels/🔍️inspection/🖼️drawing-work/🦀️.rs",
  "✏️editor/🎮️commands/🖼️add-frame/🦀️.rs",
  "✏️editor/🎮️commands/➕️add-page/🦀️.rs",
  "✏️editor/🎮️commands/📥️canvas-drop/🦀️.rs",
  "✏️editor/🎭️modes/✏️edit/🪟️windows/📐️blueprint/🦀️.rs",
];

export function assertLayoutSelectionSources(sourceRoot) {
  const conditions = [
    ["frame membership declaration", /hierarchy:\s*HierarchyProvider::Topology/],
    ["frame membership projection", /fn interaction_topology\b[\s\S]*?TopologyNode\b/],
    ["explicit page row window target", /"pageId":\s*page_id,\s*"windowId":\s*window_id/],
  ];
  for (const [index, [description, pattern]] of conditions.entries()) {
    const path = join(sourceRoot, product, selectionSources[index]);
    assert.match(readFileSync(path, "utf8"), pattern, "Layout interaction journey requires " + description);
  }
}

export function assertLayoutClipboardIdentitySources(sourceRoot) {
  const authoring = readFileSync(join(sourceRoot, product, fidelitySources[0]), "utf8");
  const editor = readFileSync(join(sourceRoot, product, selectionSources[1]), "utf8");
  assert.match(authoring, /operation\.entity_id\(kind,\s*&format!\("paste-\{index\}"\)\)/, "Clipboard identity requires operation-derived resource IDs");
  assert.match(editor, /clipboard::paste\(doc\.snapshot,\s*&page\.id,\s*fragment,\s*placement,\s*operation\)/, "Clipboard identity requires the mounted Editor Paste route");
}

export function layoutPublicationSources(scope) {
  assert.ok(scope === "ownership" || scope === "current", "provide the ownership or current source scope");
  return [...ownershipSources, ...(scope === "current" ? fidelitySources : [])].map(name => product + "/" + name);
}

export function verifyLayoutPublication(moduleRoot, sourceRoot, scope) {
  const read = file => readFileSync(join(moduleRoot, file));
  const receiptBytes = read("🧾️receipt.json");
  const receipt = JSON.parse(receiptBytes);
  const sources = JSON.parse(read("🧾️sources.json"));
  const transpile = JSON.parse(read("🧾️transpile.json"));

  assert.equal(receipt.pluginId, "layout");
  assert.equal(receipt.profile, "prototype");
  assert.equal(receipt.sourceTreeDigest, sources.sourceTreeDigest);
  assert.equal(sha(receiptBytes), transpile.componentReceiptSha256);
  assert.equal(receipt.wasmSha256, transpile.rawComponentSha256);
  assert.equal(sha(read("🛂️.descriptor.semio")), receipt.semanticDescriptorSha256, "published semantic descriptor");

  const compiled = new Map(sources.rows);
  const authoredSources = layoutPublicationSources(scope);
  for (const path of authoredSources) {
    assert.ok(compiled.has(path), "compiled source " + path);
    assert.equal(compiled.get(path), sha(readFileSync(join(sourceRoot, path))), "compiled source " + path);
  }

  const hashBuffer = Buffer.allocUnsafe(1024 * 1024);
  const binaries = transpile.optimized?.length ? transpile.optimized : transpile.transpile.files;
  const cores = binaries.filter(file => file.path.endsWith(".wasm"));
  assert.ok(cores.length > 0, "browser guest core files");
  const files = Object.fromEntries(cores.map(file => {
    assert.equal(file.path, basename(file.path), "published core must be a module file");
    assert.equal(fileSha256(join(moduleRoot, file.path), hashBuffer), file.sha256, "published core " + file.path);
    return [file.path, file.sha256];
  }));
  files["🔣️.json"] = sha(read("🔣️.json"));
  files["🌉️bridge.js"] = sha(read("🌉️bridge.js"));
  return { sourceRoot: resolve(sourceRoot), scope, sourceTree: receipt.sourceTreeDigest, semanticDescriptor: receipt.semanticDescriptorSha256, wasm: receipt.wasmSha256, verifiedSources: authoredSources.length, files };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [moduleRoot, output, sourceRoot, scope] = process.argv.slice(2);
  assert.ok(moduleRoot && output && sourceRoot && scope, "provide the managed module root, proof path, exact source root, and source scope");
  const proof = verifyLayoutPublication(moduleRoot, sourceRoot, scope);
  writeFileSync(output, JSON.stringify(proof.files, null, 2) + "\n");
  console.log(JSON.stringify(proof));
}
