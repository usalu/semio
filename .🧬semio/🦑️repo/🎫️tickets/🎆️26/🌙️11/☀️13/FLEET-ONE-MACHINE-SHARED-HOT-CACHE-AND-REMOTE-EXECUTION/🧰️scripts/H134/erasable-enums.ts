import { rewriteEnums } from "./erasable-fix.ts";
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
const [outDir, ...files] = process.argv.slice(2);
for (const f of files) {
  const base = existsSync(join(outDir, f)) ? join(outDir, f) : f;
  const r = rewriteEnums(f, readFileSync(base, "utf8")); if (r.issues.length) console.error(r.issues);
  const to = join(outDir, f); mkdirSync(dirname(to), { recursive: true }); writeFileSync(to, r.out);
}
