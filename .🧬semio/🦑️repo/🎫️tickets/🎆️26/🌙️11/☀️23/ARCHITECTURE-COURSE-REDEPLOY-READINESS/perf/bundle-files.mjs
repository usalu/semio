/** 🗺️ Attributes the bytes of the entry chunk of a sourcemapped build to individual source files matching a substring. Usage: node bundle-files.mjs <dist directory> <substring> [top N] */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { SourceMapConsumer } from "source-map-js";

const [dist, needle, top = "25"] = process.argv.slice(2);
const html = readFileSync(join(dist, "index.html"), "utf8");
const entry = /<script[^>]*src="\/assets\/([^"]+)"/u.exec(html)[1];
const code = readFileSync(join(dist, "assets", entry), "utf8");
const map = new SourceMapConsumer(JSON.parse(readFileSync(join(dist, "assets", entry + ".map"), "utf8")));
const lines = code.split("\n");
const marks = [];
map.eachMapping((m) => marks.push(m));
marks.sort((a, b) => a.generatedLine - b.generatedLine || a.generatedColumn - b.generatedColumn);
const sizes = new Map();
for (let i = 0; i < marks.length; i++) {
  const m = marks[i], n = marks[i + 1];
  const end = n && n.generatedLine === m.generatedLine ? n.generatedColumn : (lines[m.generatedLine - 1]?.length ?? 0) + 1;
  if (m.source?.includes(needle)) sizes.set(m.source, (sizes.get(m.source) ?? 0) + Math.max(0, end - m.generatedColumn));
}
for (const [s, b] of [...sizes].sort((a, b) => b[1] - a[1]).slice(0, Number(top))) console.log(`${(b / 1024).toFixed(1).padStart(7)} kB  ${s.split("/").slice(-4).join("/")}`);
