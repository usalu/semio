import { readFileSync, readdirSync } from "node:fs";
import { SourceMapConsumer } from "/Users/ueli/Documents/semio/node_modules/source-map-js/source-map.js";
const dir = process.argv[2], needle = process.argv[3];
const f = readdirSync(dir + "/assets").find((n) => n.startsWith("🌐️-") && n.endsWith(".js"));
const code = readFileSync(`${dir}/assets/${f}`, "utf8").split("\n");
const map = new SourceMapConsumer(JSON.parse(readFileSync(`${dir}/assets/${f}.map`, "utf8")));
const seen = new Set();
map.eachMapping((m) => { if (m.source?.includes(needle) && m.name && !seen.has(m.name)) { seen.add(m.name); } });
console.log([...seen].join(" "));
