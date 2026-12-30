const fs = require("node:fs");
const path = require("node:path");
const { parsePatch, applyPatch } = require("diff");
const TreeSitter = require("web-tree-sitter");

async function main() {
  const patch = fs.readFileSync(path.join(__dirname, "🧩️binary-registration.patch"), "utf8");
  const files = parsePatch(patch);
  if (files.length !== 5) throw Error(`expected five patch files, got ${files.length}`);
  await TreeSitter.init();
  const parser = new TreeSitter();
  parser.setLanguage(await TreeSitter.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  const bad = parser.parse("fn incomplete(");
  if (!bad.rootNode.hasError()) throw Error("parser accepted invalid control");
  bad.delete();
  let rust = 0;
  for (const file of files) {
    if (!file.oldFileName.startsWith("a/") || file.newFileName !== "b/" + file.oldFileName.slice(2)) throw Error("unexpected patch path");
    const sourcePath = file.oldFileName.slice(2), original = fs.readFileSync(sourcePath, "utf8");
    const candidate = applyPatch(original, file, { fuzzFactor: 0 });
    if (candidate === false) throw Error(`patch context mismatch: ${sourcePath}`);
    const changedLines = original.split("\n");
    changedLines[file.hunks[0].oldStart - 1] = "PATCH_NEGATIVE_CONTROL";
    if (applyPatch(changedLines.join("\n"), file, { fuzzFactor: 0 }) !== false) throw Error(`context negative control did not fail: ${sourcePath}`);
    if (sourcePath.endsWith("🦀️.rs")) {
      rust++;
      const tree = parser.parse(candidate);
      if (tree.rootNode.hasError()) throw Error(`Rust syntax error in ${sourcePath}`);
      tree.delete();
    }
    console.log(JSON.stringify({path:sourcePath, context:"exact", changed:candidate !== original}));
  }
  if (rust !== 1) throw Error(`expected one Rust file, got ${rust}`);
  parser.delete();
}
main().catch(error => { console.error(error); process.exitCode = 1; });
