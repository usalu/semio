import { readFileSync, writeFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
const dir = join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws");
const law = await import(join(dir, readdirSync(dir).find((n) => n.endsWith("language-catalogs")), "🟦️.ts"));
const file = join(dir, readdirSync(dir).find((n) => n.endsWith("language-catalogs")), "🔒️allowlist/🔣️.json");
const old = readFileSync(file, "utf8"), prior = JSON.parse(old);
const sources = law.readLanguageLawSourcesV1(process.cwd());
const cut = law.languageLawAllowlistV1(sources);
for (const [p, n] of Object.entries(cut.files)) if (n > (prior.files[p] ?? 0)) { console.log("GROWN", p, prior.files[p] ?? 0, n); process.exit(1); }
for (const [p, n] of Object.entries(cut.defaults)) if (n > (prior.defaults[p] ?? 0)) { console.log("GROWN defaults", p, prior.defaults[p] ?? 0, n); process.exit(1); }
const next = { version: 1, ceiling: Math.min(prior.ceiling, cut.ceiling), files: cut.files, defaultsCeiling: Math.min(prior.defaultsCeiling, cut.defaultsCeiling), defaults: cut.defaults };
const text = JSON.stringify(next, null, 1) + (old.endsWith("\n") ? "\n" : "");
writeFileSync(file, text);
console.log(prior.ceiling, "->", next.ceiling, prior.defaultsCeiling, "->", next.defaultsCeiling, "files", Object.keys(prior.files).length, "->", Object.keys(next.files).length);
