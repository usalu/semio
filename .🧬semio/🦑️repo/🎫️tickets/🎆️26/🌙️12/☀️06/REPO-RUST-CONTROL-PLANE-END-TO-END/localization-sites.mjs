import { readFileSync, writeFileSync } from "node:fs";
const L = process.cwd() + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🗣️language-catalogs";
const law = await import(L + "/🟦️.ts");
const findings = JSON.parse(readFileSync(process.argv[2], "utf8"));
const out = [];
for (const f of findings) {
  if (f.rule !== "prose-literal") continue;
  const m = /allowed=(\d+) actual=(\d+)/.exec(f.detail);
  const text = readFileSync(f.path, "utf8");
  const lines = text.split("\n");
  const sites = [];
  lines.forEach((line, i) => { if (law.proseSitesV1(line) > 0 && !/^\s*(\/\/|\/\*|\*)/.test(line)) sites.push({ line: i + 1, n: law.proseSitesV1(line), text: line }); });
  out.push({ path: f.path, allowed: +m[1], actual: +m[2], sites });
}
writeFileSync(process.argv[3], JSON.stringify(out));
console.log(out.length, out.reduce((s, x) => s + x.actual - x.allowed, 0), out.filter(x => x.allowed > 0).length);
