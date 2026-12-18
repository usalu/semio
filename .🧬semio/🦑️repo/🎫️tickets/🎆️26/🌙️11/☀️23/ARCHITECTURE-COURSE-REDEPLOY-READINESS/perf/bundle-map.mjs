/** 🗺️ Attributes the bytes of every chunk of an unminified sourcemapped build to its source packages. Usage: node bundle-map.mjs <dist directory> [top N] */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { SourceMapConsumer } from "source-map-js";

const dist = process.argv[2];
const top = Number(process.argv[3] ?? 12);
const assets = join(dist, "assets");
const html = readFileSync(join(dist, "index.html"), "utf8");
const entry = /<script[^>]*src="\/assets\/([^"]+)"/u.exec(html)?.[1];
const group = (source) => { const s = source.replaceAll("\\", "/"); const m = /node_modules\/((?:@[^/]+\/)?[^/]+)\//u.exec(s); if (m) return m[1]; const i = s.indexOf("🧰️framework/"); return i >= 0 ? s.slice(i).split("/").slice(0, 4).join("/") : s.split("/").slice(-3).join("/"); };
for (const file of readdirSync(assets).filter((f) => f.endsWith(".js"))) {
  const code = readFileSync(join(assets, file), "utf8");
  let map; try { map = new SourceMapConsumer(JSON.parse(readFileSync(join(assets, file + ".map"), "utf8"))); } catch { continue; }
  const lines = code.split("\n");
  const sizes = new Map();
  let last = null;
  const marks = [];
  map.eachMapping((m) => marks.push(m));
  marks.sort((a, b) => a.generatedLine - b.generatedLine || a.generatedColumn - b.generatedColumn);
  for (let i = 0; i < marks.length; i++) {
    const m = marks[i], n = marks[i + 1];
    const end = n && n.generatedLine === m.generatedLine ? n.generatedColumn : (lines[m.generatedLine - 1]?.length ?? 0) + 1;
    const g = m.source ? group(m.source) : "(generated)";
    sizes.set(g, (sizes.get(g) ?? 0) + Math.max(0, end - m.generatedColumn));
  }
  const total = code.length;
  if (total < 20000) continue;
  const gz = (await import("node:zlib")).gzipSync(code).length;
  console.log(`\n${file === entry ? "ENTRY " : ""}${file} ${(total / 1024).toFixed(0)} kB raw, ${(gz / 1024).toFixed(0)} kB gz`);
  for (const [g, b] of [...sizes].sort((a, b) => b[1] - a[1]).slice(0, top)) console.log(`  ${(b / 1024).toFixed(1).padStart(7)} kB (~${((b / total) * gz / 1024).toFixed(1)} gz)  ${g}`);
}
