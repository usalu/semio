import assert from "node:assert/strict";
import Parser from "web-tree-sitter";

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(".cache/b/d/m/j/6fdf5f5fded7e2654d30/node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
const root = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing";
const standard = `${root}/🏅️standards/🔖️1/🪆️subsets/✳️any`;
const rustFiles = [
  `${root}/🔨️modules/🏠️host/🧰️owned/🏟️arena/🔓️owned-field-decode/🦀️.rs`,
  ...["🖼️picture-pixels/🦀️.rs", "🖼️picture-pixels/🧪️tests/🦀️.rs", "🖼️image/🔎️thumbnail/🦀️.rs", "🧵️vector/🦀️.rs", "🎬️scene/📋️prepare/🦀️.rs", "🎬️scene/📋️prepare/🧪️tests/🔬️unit/🦀️.rs", "🎬️scene/🖼️picture/🦀️.rs", "🎬️scene/🖼️picture/🧪️tests/🔬️unit/🦀️.rs"].map(path => `${standard}/🧬️schema/${path}`),
  ...["📌️panels/🔍️properties/🦀️.rs", "📌️panels/🔍️properties/🧱️pattern/🦀️.rs", "📌️panels/🔍️properties/🧪️tests/🎛️selection/🦀️.rs", "🖥️play-app/🦀️.rs"].map(path => `${standard}/✏️editor/${path}`),
  ...["✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs", "✏️editor/🖐️gesture-owners/🦀️.rs", "✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/♻️window-cache/🦀️.rs", "✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/♻️window-cache/🧪️.rs", "✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🗺️window-picture/🦀️.rs", "✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🗺️window-picture/🧪️authority/🦀️.rs", "👁️viewer/🦀️.rs", "👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs", "👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🧪️tests/🔬️unit/🦀️.rs"].map(path => `${standard}/${path}`),
  ...["🎬️scene/🧵️mounted/🦀️.rs", "🎬️scene/🧵️mounted/🔎️picker-jobs/🦀️.rs", "🎬️scene/🧵️mounted/🧪️tests/🔬️unit/🦀️.rs", "🎬️scene/📦️canvas-output/🦀️.rs", "🎬️scene/📦️canvas-output/🚧️excess/🦀️.rs", "🎬️scene/📦️canvas-output/🚧️excess/🧪️tests/🔬️unit/🦀️.rs", "🎬️scene/📦️canvas-output/🔎️picker-previews/🧪️interest/🦀️.rs", "🎬️scene/📦️canvas-output/🔎️picker-previews/🦀️.rs", "🎬️scene/📦️canvas-output/🔎️picker-previews/♻️reuse/🦀️.rs", "🎬️scene/📦️canvas-output/🧲️candidates/🦀️.rs", "🎬️scene/📦️canvas-output/🖼️candidate-raster/🦀️.rs", "🖼️image/🔎️thumbnail/🎟️funded/🦀️.rs"].map(path => `${standard}/🧬️schema/${path}`),
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🗺️canvas-manifest/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🧪️tests/🗺️canvas-manifest/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🧪️tests/🚚️scene-resources/🦀️.rs",
  "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/✋️canvas-gesture/🦀️.rs",
  "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/👁️view/🦀️.rs",
  "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs",
  "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🎨️style/🦀️.rs",
  "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🔬️unit/🦀️.rs",
];
const errorsIn = (source) => {
  const tree = parser.parse(source);
  const errors = [];
  const nodes = [tree.rootNode];
  while (nodes.length) {
    const node = nodes.pop();
    if (node.type === "ERROR" || node.isMissing()) {
      errors.push({line: node.startPosition.row+1, type: node.type, context: node.parent.text.slice(0,200)});
    }
    if (node.hasError()) nodes.push(...node.children);
  }
  tree.delete();
  return errors;
};
for (const path of rustFiles) {
  const original = Bun.spawn(["repo", "tools", "exec", "--light", "git", "--", "show", `HEAD:${path}`], { stdout: "pipe", stderr: "ignore" });
  const text = await new Response(original.stdout).text();
  const baseline = await original.exited === 0 ? errorsIn(text) : [];
  const working = errorsIn(await Bun.file(path).text());
  const unexpected = working.filter(({type,context}) => !baseline.some(old => old.type===type && old.context===context));
  assert.deepEqual(unexpected, [], path);
  if (working.length) console.log(`${path}: ${working.length} pre-existing grammar diagnostics`);
}
console.log(`Checked ${rustFiles.length} native image integrity sources and test files for new grammar diagnostics.`);
