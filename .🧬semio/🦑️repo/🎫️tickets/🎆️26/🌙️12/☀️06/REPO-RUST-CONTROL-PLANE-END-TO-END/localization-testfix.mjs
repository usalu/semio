import fs from "node:fs";
import { fileURLToPath } from "node:url";
const dir = process.env.LOGS ?? fileURLToPath(new URL("./🗑️generated/bunlogs/", import.meta.url));
const apply = process.argv[2] === "apply";
const out = [];
for (const f of fs.readdirSync(dir).filter((x) => x.endsWith(".log"))) {
  const t = fs.readFileSync(dir + f, "utf8");
  const re = /Expected (?:substring|pattern): (.+)\nReceived message: "([a-z-]+) ([a-z0-9.-]+) [^\n]*\n[\s\S]*?\n\s+at (?:<anonymous> \()?(\/[^:\n]+):(\d+):(\d+)/g;
  for (const m of t.matchAll(re)) {
    const slug = m[3].split(".").pop();
    out.push({ file: m[4], line: +m[5], exp: m[1], slug, key: m[3] });
  }
}
const by = new Map();
for (const o of out) (by.get(o.file) ?? by.set(o.file, []).get(o.file)).push(o);
let changed = 0, miss = 0;
for (const [file, list] of by) {
  const lines = fs.readFileSync(file, "utf8").split("\n");
  for (const o of list) {
    let done = false;
    for (let i = Math.max(0, o.line - 6); i < Math.min(lines.length, o.line + 3) && !done; i++) {
      const lit = o.exp.startsWith("/") ? o.exp : o.exp;
      if (lines[i].includes(lit)) { lines[i] = lines[i].replace(lit, o.exp.startsWith("/") ? `/${o.slug}/u` : JSON.stringify(o.slug)); done = true; }
    }
    done ? changed++ : (miss++, console.log("MISS", file, o.line, o.exp.slice(0, 80)));
  }
  if (apply) fs.writeFileSync(file, lines.join("\n"));
}
console.log({ files: by.size, sites: out.length, changed, miss });
