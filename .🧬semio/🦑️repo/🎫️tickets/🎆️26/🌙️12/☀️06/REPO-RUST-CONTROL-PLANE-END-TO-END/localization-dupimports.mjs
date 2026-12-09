import { readFileSync, writeFileSync } from "node:fs";
const fix = process.argv[3] === "fix";
const files = new Set();
for (const f of process.argv[2].split(",")) for (const c of JSON.parse(readFileSync(f, "utf8")).changed) files.add(c.path);
let bad = 0;
for (const file of files) {
  const text = readFileSync(file, "utf8");
  const re = /^import\s*(?!type\b)\{([^}]*)\}\s*from\s*["']([^"']+)["'](?:\s+with\s*\{[^}]*\})?;?[ \t]*$/gmu;
  const seen = new Map(), dups = [];
  for (const m of text.matchAll(re)) for (const raw of m[1].split(",")) { const name = raw.trim().split(/\s+as\s+/u).pop(); if (!name) continue; if (seen.has(name) && /^(?:refuse|say)/u.test(name)) dups.push({ name, m }); else seen.set(name, m); }
  if (dups.length === 0) continue;
  bad++;
  console.log(file.slice(-70), dups.map((d) => d.name).join(","));
  if (fix) {
    let next = text;
    for (const { name, m } of dups.reverse()) {
      const names = m[1].split(",").map((s) => s.trim()).filter((s) => s && s.split(/\s+as\s+/u).pop() !== name);
      const line = m[0];
      const replacement = names.length === 0 ? "" : line.replace(/\{[^}]*\}/u, `{ ${names.join(", ")} }`);
      next = next.replace(line, replacement === "" ? "" : replacement);
      if (replacement === "") next = next.replace(/^\n/u, "");
    }
    writeFileSync(file, next);
  }
}
console.log(bad, "files with duplicates");
