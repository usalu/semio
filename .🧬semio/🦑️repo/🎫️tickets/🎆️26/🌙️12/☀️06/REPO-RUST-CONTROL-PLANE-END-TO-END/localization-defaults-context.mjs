import { readFileSync } from "node:fs";
const findings = JSON.parse(readFileSync(process.argv[2], "utf8")).filter((x) => x.rule === "default-language");
const D = { "en-fallback": /\?\?\s*["']en["']|\|\|\s*["']en["']|\breturn\s*["']en["']/u, "first-language": /\blanguages\s*\[\s*0\s*\]/u, "de-or-en": /\?\s*["']de["']\s*:\s*["']en["']/u };
const only = process.argv[3];
for (const x of findings) {
  if (only && !x.path.includes(only)) continue;
  const ln = +x.detail.split(":")[0], name = x.detail.split(":")[1];
  const line = readFileSync(x.path, "utf8").split("\n")[ln - 1], m = D[name].exec(line);
  console.log(`${x.path.split("/").slice(-3).join("/")}:${ln} ${name}\n   ...${line.slice(Math.max(0, m.index - 220), m.index + 160)}...`);
}
