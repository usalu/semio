import { readFileSync, readdirSync } from "node:fs";
import { SourceMapConsumer } from "/Users/ueli/Documents/semio/node_modules/source-map-js/source-map.js";
const [dir, src, name] = process.argv.slice(2);
const f = readdirSync(dir + "/assets").find((n) => n.startsWith("🌐️-") && n.endsWith(".js"));
const lines = readFileSync(`${dir}/assets/${f}`, "utf8").split("\n");
const map = new SourceMapConsumer(JSON.parse(readFileSync(`${dir}/assets/${f}.map`, "utf8")));
const ids = new Set();
map.eachMapping((m) => { if (m.source?.includes(src) && m.name === name) ids.add(lines[m.generatedLine - 1].slice(m.generatedColumn).match(/^[\w$]+/)?.[0]); });
console.log([...ids]);
for (const id of ids) { if (!id) continue; const re = new RegExp(`(?<![\\w$.])${id.replace("$","\\$")}(?![\\w$])`, "g");
  const text = lines.join("\n"); let m, n = 0; while ((m = re.exec(text)) && n++ < 8) console.log(id, m.index, JSON.stringify(text.slice(Math.max(0, m.index - 60), m.index + 60))); }
