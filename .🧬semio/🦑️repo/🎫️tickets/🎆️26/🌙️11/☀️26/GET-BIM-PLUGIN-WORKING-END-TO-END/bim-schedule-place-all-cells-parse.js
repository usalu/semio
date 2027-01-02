const Parser = require('web-tree-sitter');
const fs = require('fs');
const path = require('path');
const base = path.join(import.meta.dir, '🗑️generated');
const review = JSON.parse(fs.readFileSync(path.join(base, 'bim-schedule-place-all-cells-review.json'), 'utf8'));
await Parser.init();
const lang = await Parser.Language.load('/Users/ueli/Documents/semio/.cache/b/d/m/bun-cache/tree-sitter-wasms@0.1.13@@192.168.178.70@@@1/out/tree-sitter-rust.wasm');
const parser = new Parser(); parser.setLanguage(lang);
let bad = 0;
for (const change of review.changes.filter(change => change.path.endsWith(".rs"))) {
  const code = fs.readFileSync(path.join(base, 'schedule-place-all-cells-objects', change.after), 'utf8');
  const tree = parser.parse(code);
  const errors = [];
  function walk(n) { if (n.type === 'ERROR' || n.isMissing()) errors.push(n.type + '@' + (n.startPosition.row + 1) + ':' + (n.startPosition.column + 1)); for (const child of n.children) walk(child); }
  walk(tree.rootNode);
  console.log(change.after, errors.length ? errors.join(', ') : 'parsed');
  if (errors.length) bad++;
}
if (bad) process.exit(1);
