import { readFileSync } from "node:fs";
const [input, output] = process.argv.slice(2);
const src = JSON.parse(readFileSync(input, "utf8")), out = JSON.parse(readFileSync(output, "utf8"));
const ph = (s) => [...new Set([...s.replace(/\{\{|\}\}/gu, "").matchAll(/\{([A-Za-z_]\w*)\}/gu)].map((m) => m[1]))].sort().join(",");
let bad = 0;
if (!Array.isArray(out) || out.length !== src.length) { console.log(`length ${out?.length} != ${src.length}`); process.exit(1); }
src.forEach((en, i) => {
  const row = out[i], e = row?.en ?? en;
  if (typeof row?.de !== "string" || row.de === "") { console.log(`#${i} no de`); bad++; return; }
  if (ph(e) !== ph(row.de)) { console.log(`#${i} placeholders ${ph(e)} vs ${ph(row.de)}: ${row.de}`); bad++; }
  if (/\{(?!\{)|(?<!\})\}(?!\})/u.test(row.de.replace(/\{\{|\}\}|\{[A-Za-z_]\w*\}/gu, ""))) { console.log(`#${i} stray brace: ${row.de}`); bad++; }
});
console.log(bad === 0 ? "OK" : `${bad} problems`);
process.exit(bad === 0 ? 0 : 1);
