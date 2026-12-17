import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const skip = new Set(["target", "node_modules", ".cache", ".git", ".🧬semio", "dist", "test-results"]);
const owner = "semio-os-flow-drawing", dependency = "semio-framework-value-source-hold";
let seen = 0, missing = 0, changed = 0;
function visit(dir: string): void {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory() && !skip.has(entry.name)) visit(path);
    else if (entry.isFile() && entry.name === "Cargo.lock") {
      const source = readFileSync(path, "utf8");
      if (!source.includes(`name = "${owner}"`)) continue;
      const lock = Bun.TOML.parse(source) as { package: { name: string; dependencies?: string[] }[] };
      const rows = lock.package.filter(row => row.name === owner);
      if (rows.length !== 1 || !lock.package.some(row => row.name === dependency)) throw Error(`invalid records: ${path}`);
      seen++;
      if (rows[0]!.dependencies?.includes(dependency)) continue;
      missing++;
      if (!process.argv.includes("--apply")) continue;
      const start = source.indexOf(`name = "${owner}"`), end = source.indexOf("[[package]]", start), stop = end < 0 ? source.length : end;
      const record = source.slice(start, stop), anchor = ' "semio-framework-value-derive",\n';
      if (!record.includes(anchor)) throw Error(`missing sorted anchor: ${path}`);
      const updated = record.replace(anchor, anchor + ` "${dependency}",\n`);
      if (readFileSync(path, "utf8") !== source) throw Error(`concurrent update: ${path}`);
      writeFileSync(path, source.slice(0, start) + updated + source.slice(stop));
      changed++;
    }
  }
}
visit(process.cwd());
if (!seen) throw Error("no drawing records");
console.log(JSON.stringify({ seen, missing, changed }));
