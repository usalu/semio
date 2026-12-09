import { readFileSync, writeFileSync } from "node:fs";
const fix = process.argv[3] === "fix";
const files = new Set();
for (const f of process.argv[2].split(",")) for (const c of JSON.parse(readFileSync(f, "utf8")).changed) files.add(c.path);
for (const file of files) {
  let text = readFileSync(file, "utf8");
  const decl = [...text.matchAll(/\b(?:const|let|var|function|class)\s+((?:refuse|say)\w+V1)\b/gu)].map((m) => m[1]);
  if (decl.length === 0) continue;
  for (const name of new Set(decl)) {
    const imp = new RegExp(`^import\\s*\\{[^}]*\\b${name}\\b[^}]*\\}\\s*from[^\\n]*$`, "mu");
    if (!imp.test(text)) continue;
    console.log(file.slice(-80), name);
    if (fix) text = text.replace(new RegExp(`^import\\s*\\{\\s*${name}\\s*\\}\\s*from[^\\n]*\\n`, "mu"), "");
  }
  if (fix) writeFileSync(file, text);
}
