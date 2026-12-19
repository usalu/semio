/** 🔎️ Maps minified function names of the entry chunk of a sourcemapped build to their source files and lines. Usage: node whois.mjs <dist> <name>... */
import { readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire("/Users/ueli/Documents/semio/node_modules/");
const { SourceMapConsumer } = require("source-map-js");
const [dist, ...names] = process.argv.slice(2);
const f = readdirSync(dist + "/assets").find((n) => n.startsWith("🌐️-") && n.endsWith(".js"));
const lines = readFileSync(`${dist}/assets/${f}`, "utf8").split("\n");
const map = new SourceMapConsumer(JSON.parse(readFileSync(`${dist}/assets/${f}.map`, "utf8")));
for (const name of names) {
  for (let i = 0; i < lines.length; i++) {
    const m = new RegExp(`(?:function ${name.replace("$", "\\$")}\\(|[,; ]${name.replace("$", "\\$")}=(?:\\(|async|function))`).exec(lines[i]);
    if (m) { const o = map.originalPositionFor({ line: i + 1, column: m.index + 1 }); console.log(name, "→", o.source?.split("/").slice(-3).join("/"), o.line, o.name); break; }
  }
}
