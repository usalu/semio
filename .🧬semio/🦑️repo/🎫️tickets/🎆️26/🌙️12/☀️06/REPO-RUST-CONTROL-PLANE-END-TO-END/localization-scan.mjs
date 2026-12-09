import { readFileSync, writeFileSync } from "node:fs";
const L = process.cwd() + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🗣️language-catalogs";
const law = await import(L + "/🟦️.ts");
const allowlist = JSON.parse(readFileSync(L + "/🔒️allowlist/🔣️.json", "utf8"));
const f = law.languageLawFindingsV1(law.readLanguageLawSourcesV1(process.cwd()), allowlist);
const out = process.argv[2]; if (out) writeFileSync(out, JSON.stringify(f));
const by = {}; for (const x of f) by[x.rule] = (by[x.rule] ?? 0) + 1;
console.log(JSON.stringify(by));
