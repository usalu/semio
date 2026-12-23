const { R, Z, make, layersOf, fs, path } = require("./lib.cjs");
const V = "✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx";
const BROWSER = [`${V}/🚀️entry/🟦️.ts`, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🟦️.tsx"];
const SERVE = [`${V}/🏗️builder/🌐️vite/🟦️.ts`];
function walk(layers, roots) {
  const w = make(layers), seen = new Set(), problems = [], queue = [], external = new Set();
  const add = (f, from) => { if (!seen.has(f)) { seen.add(f); queue.push(f); } };
  for (const r of roots) add(path.join(R, r));
  while (queue.length) {
    const file = queue.shift();
    if (!/\.(ts|tsx|mts|cts|js|mjs|jsx)$/.test(file) || /\.d\.[mc]?ts$/.test(file)) continue;
    const info = w.parse(file);
    const short = f => (w.relOf(f) ?? f);
    for (const i of info.imports) {
      const spec = i.spec.replace(/\?.*$/, "");
      if (/\.css$/.test(spec) && !/^[./]/.test(spec) && fs.existsSync(`${R}/node_modules/${spec}`)) continue;
      if (/^(node|bun|virtual):/.test(spec) || spec === "bun") continue;
      let target = w.resolve(spec, file);
      if (!target && /^[./]/.test(spec)) { const p = path.resolve(path.dirname(file), spec); if (w.host.fileExists(p)) target = p; }
      if (!target) {
        try { const b = require("module"); if (b.isBuiltin(spec)) continue; } catch {}
        problems.push({ kind: "module", spec: i.spec, from: short(file), type: !!i.type, names: i.names }); continue;
      }
      if (target.includes("/node_modules/") || !target.startsWith(R + "/") || target.startsWith(R + "/.cache/")) { external.add(spec); continue; }
      if (/\.d\.[mc]?ts$/.test(target)) continue;
      add(target);
      if (i.names.length && !/\.json$/.test(target) && !i.spec.includes("?")) {
        const exports = w.exportsOf(target);
        if (exports) for (const n of i.names) if (!exports.has(n)) problems.push({ kind: "name", spec: n, from: short(file), target: short(target), type: !!i.type });
      }
    }
    for (const a of info.assets) { if (!/^\.\.?\//.test(a) && !/^[^:]*$/.test(a)) continue; const p = path.resolve(path.dirname(file), a.replace(/\?.*$/, "")); if (/\.(ts|tsx|js|mjs)$/.test(p)) { if (w.host.fileExists(p)) add(p); else problems.push({ kind: "asset", spec: a, from: short(file) }); } }
  }
  return { seen, problems, external };
}
module.exports = { walk, BROWSER, SERVE };
if (require.main === module) {
  const layers = layersOf(process.argv.slice(2));
  for (const [label, roots] of [["browser", BROWSER], ["serve", SERVE]]) {
    const { seen, problems, external } = walk(layers, roots);
    console.log(`== ${label}: ${seen.size} files, ${external.size} external specifiers, ${problems.length} unresolved`);
    for (const p of problems) console.log(`${p.kind}${p.type ? "(type)" : ""} ${p.spec} <- ${(process.env.FULL ? p.from : p.from.replace(/.*📺️renderer\/🧑‍🎨engine\/🧱️elements\//, "E/"))}${p.target ? "  in " + (process.env.FULL ? p.target : p.target.replace(/.*📺️renderer\/🧑‍🎨engine\/🧱️elements\//, "E/")) : ""}`);
  }
}
