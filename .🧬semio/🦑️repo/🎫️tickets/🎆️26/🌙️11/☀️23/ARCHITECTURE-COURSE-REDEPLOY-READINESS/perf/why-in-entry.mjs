/** 🧭️ Prints the chain of static imports that pulls a module into the entry chunk: breadth-first over value imports from the course app module. Usage: node why-in-entry.mjs <substring of the module path> */
import { readFileSync, existsSync, readdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
const root = "/Users/ueli/Documents/semio/";
const ui = root + "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/";
const alias = [[/^@semio-tech\/ui-react\/chrome$/, ui + "🪟️chrome/🟦️.ts"], [/^@semio-tech\/ui-react$/, ui + "📦️packages/🟦️typescript/🟦️.tsx"], [/^@semio-tech\/course$/, root + "🧰️framework/🛍️products/📚️course/📦️packages/🟦️typescript/🟦️.ts"], [/^@semio-tech\/ui-react\/i18n$/, ui + "📦️packages/🟦️typescript/🌐️i18n.ts"]];
const start = root + "🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/📚️app/🟦️.tsx";
const uiRoot = root + "🧰️framework/🔨️modules/🖱️ui/";
const byName = (dir, name) => { const d = readdirSync(dir).find((e) => e.replace(/^[^\p{L}\p{N}]+/u, "") === name); return d ? dir + d : undefined; };
const uiSpec = (spec) => { const m = /^@semio-tech\/ui\/(elements|modules)\/(.+)$/u.exec(spec); if (!m) return undefined; const base = byName(uiRoot + (m[1] === "elements" ? "🧱️elements/" : "🔨️modules/"), m[2].split("/")[0]); return base ? base + m[2].slice(m[2].split("/")[0].length) : undefined; };
const needle = process.argv[2];
const seen = new Map([[start, null]]);
const queue = [start];
const pick = (p) => [p, p + ".ts", p + ".tsx", p + "/🟦️.ts", p + "/🟦️.tsx"].find((c) => existsSync(c) && !c.endsWith("/") && /\.(ts|tsx)$/.test(c));
while (queue.length) {
  const file = queue.shift();
  if (file.includes(needle)) { const chain = []; for (let f = file; f; f = seen.get(f)) chain.push(f.replace(root, "")); console.log(chain.reverse().join("\n  -> ")); process.exit(0); }
  const src = readFileSync(file, "utf8");
  const re = /^(?:import|export)\s+(?!type\b)([^;]*?)\sfrom\s+"([^"]+)"|^import\s+"([^"]+)"/gmu;
  for (const m of src.matchAll(re)) {
    const spec = m[2] ?? m[3]; if (!spec) continue;
    if (m[1] && /^\{\s*(type\s+[^,}]+,?\s*)+\}$/u.test(m[1].trim())) continue;
    let target;
    if (spec.startsWith(".")) target = pick(resolve(dirname(file), spec));
    else if (spec.startsWith("@semio-tech/ui/")) { const b = uiSpec(spec); target = b ? pick(b) : undefined; } else { const a = alias.find(([r]) => r.test(spec)); target = a ? pick(a[1]) ?? a[1] : undefined; }
    if (!target && process.env.WHY_DEBUG) console.error("unresolved", spec);
    if (target && existsSync(target) && !seen.has(target)) { seen.set(target, file); queue.push(target); }
  }
}
console.log("not reached");
