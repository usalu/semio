const { R, Z, make, layersOf, fs, path } = require("./lib.cjs");
const stage = process.argv[2] ?? "integration-7";
const live = make([]), over = make(layersOf([stage]));
const tree = `${Z}/${stage}/tree`;
const walk = (d, out = []) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { if (["node_modules", ".cache", ".git", "🎫️tickets", "target", "🗑️generated", ".venv"].includes(e.name)) continue; const p = `${d}/${e.name}`; if (e.isDirectory()) walk(p, out); else if (e.isFile() && /\.(ts|tsx|mts|mjs|js)$/.test(e.name)) out.push(p); } return out; };
const removed = new Map();
for (const f of walk(tree)) {
  const rel = f.slice(tree.length + 1), target = `${R}/${rel}`;
  if (!fs.existsSync(target)) continue;
  const before = live.exportsOf(target), after = over.exportsOf(target);
  if (!before || !after) { console.log("UNKNOWN exports", rel); continue; }
  const gone = [...before].filter(n => !after.has(n));
  if (gone.length) { removed.set(target, gone); console.log("removed", gone.join(","), "from", rel); }
}
const deletes = JSON.parse(fs.readFileSync(`${Z}/${stage}/stage.json`)).deletes;
let n = 0;
for (const d of ["🧰️framework", "✏️s", "🌎️hub"]) for (const file of walk(`${R}/${d}`)) {
  if (fs.existsSync(`${tree}/${file.slice(R.length + 1)}`)) continue;
  const text = fs.readFileSync(file, "utf8");
  if (![...removed].some(([, names]) => names.some(x => text.includes(x)))) continue;
  n++;
  for (const i of over.parse(file, text).imports) {
    const t = over.resolve(i.spec, file);
    if (!t) continue;
    const exports = i.names.length ? over.exportsOf(t) : null;
    if (exports) for (const name of i.names) if (!exports.has(name) && live.exportsOf(t)?.has(name)) console.log("BROKEN", name, "<-", file.slice(R.length + 1));
  }
}
console.log("removed from", removed.size, "modules; candidate importers parsed", n, "; deletes", deletes);
