import { readFileSync, existsSync } from "node:fs";
const src = readFileSync("✏️s/🔌️plugins/🖨️raster/🧪️tests/🔬️typescript-package-commands/🟦️.ts", "utf8");
const all = [...src.matchAll(/"([^"\n]+\.ts)"/g)].map(m => m[1]).filter(p => !p.startsWith("@") && !p.startsWith("node:"));
const rendererStart = src.indexOf("const rendererCases");
const renderer = [...src.slice(rendererStart).split("\n")[0].matchAll(/"([^"\n]+\.ts)"/g)].map(m => m[1]);
const cases = all.filter(p => !renderer.includes(p) || src.indexOf(`"${p}"`) < rendererStart);
const mode = process.argv[2];
const list = mode === "renderer" ? renderer : [...new Set([...cases, ...renderer])];
for (const p of list) console.log(existsSync(p) ? p : "MISSING " + p);
