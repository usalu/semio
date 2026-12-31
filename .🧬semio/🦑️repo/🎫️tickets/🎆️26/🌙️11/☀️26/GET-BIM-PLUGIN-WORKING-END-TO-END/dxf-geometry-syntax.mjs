import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import Parser from 'web-tree-sitter';

const root = path.join(import.meta.dirname, '🗑️generated', 'sheet-objects');
const ids = ['42689bdd6aaaa2c0302aa58ab18e7bbe71812c35e9a9b18ae2db2eae84ee338c', '7d038ad0a24a1c071496631fcd921e2c846ba245a8a75fafe7e2d50117df1c28'];
await Parser.init({ locateFile: () => path.join(process.cwd(), 'node_modules/web-tree-sitter/tree-sitter.wasm') });
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(path.join(process.cwd(), 'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
for (const id of ids) {
  const source = fs.readFileSync(path.join(root, id), 'utf8');
  assert.equal(Bun.SHA256.hash(source, 'hex'), id);
  const tree = parser.parse(source);
  assert.equal(tree.rootNode.hasError(), false, id);
  tree.delete();
}
const manifestId = '4f2d3ec812ce1abd493ae8bc96520925fade1000a9d219ec802e8fba85df5a83';
const manifest = fs.readFileSync(path.join(root, manifestId), 'utf8');
assert.equal(Bun.SHA256.hash(manifest, 'hex'), manifestId);
assert.equal(Bun.TOML.parse(manifest).dependencies['semio-framework-value'].workspace, true);
console.log('Pinned geometry and test parse as Rust; manifest parses and declares the workspace dependency.');
