import fs from "node:fs";
import path from "node:path";
const roots = ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library", "🧰️framework/🔨️modules/🏃️process"];
const fix = process.argv[2] === "fix";
const bad = [];
const exported = (file, name) => fs.existsSync(file) && new RegExp(`export\\s+(?:const|function)\\s+${name}\\b`).test(fs.readFileSync(file, "utf8"));
const owner = (dir, name) => { for (let d = dir; d.length > 1; d = path.dirname(d)) { const f = path.join(d, "📖️texts/🟦️.ts"); if (exported(f, name)) return f; } };
const walk = (d) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const p = path.join(d, e.name); if (e.isDirectory()) { if (e.name !== "node_modules") walk(p); } else if (/\.(ts|mjs)$/.test(e.name) && !p.includes("🧪️tests")) check(p); } };
function check(p) {
  let t = fs.readFileSync(p, "utf8");
  const used = new Set([...t.matchAll(/(?<![.\w])((?:refuse|say)[A-Z][A-Za-z]*V1)\(/g)].map((m) => m[1]));
  const missing = [...used].filter((u) => !new RegExp(`(import[^;]*\\b${u}\\b|function\\s+${u}\\b|(?:const|let|var)\\s+${u}\\b)`).test(t));
  for (const u of missing) {
    const o = owner(path.dirname(path.resolve(p)), u);
    bad.push(`${p} ${u} ${o ? "owner" : "NO-OWNER"}`);
    if (!fix || !o) continue;
    let rel = path.relative(path.dirname(path.resolve(p)), o); if (!rel.startsWith(".")) rel = "./" + rel;
    const re = new RegExp(`^import\\s*\\{([^}]*)\\}\\s*from\\s*["']${rel.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}["']`, "m");
    const m = t.match(re);
    if (m) t = t.replace(re, (x, names) => x.replace(names, ` ${names.trim()}, ${u} `));
    else { const last = [...t.matchAll(/^import\b[\s\S]*?\bfrom\s*["'][^"']+["'](?:\s*with\s*\{[^}]*\})?;?[ \t]*$/gm)].pop(); const line = `import { ${u} } from "${rel}";`; t = last ? t.slice(0, last.index + last[0].length) + "\n" + line + t.slice(last.index + last[0].length) : line + "\n" + t; }
    fs.writeFileSync(p, t);
  }
}
roots.forEach(walk);
console.log(bad.join("\n"), "\n", bad.length);
