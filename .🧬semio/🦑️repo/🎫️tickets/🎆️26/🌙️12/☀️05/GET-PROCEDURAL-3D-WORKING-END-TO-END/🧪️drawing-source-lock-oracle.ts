import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import * as TOML from "@iarna/toml";
const skip = new Set(["target", "node_modules", ".cache", ".git", ".🧬semio", "dist", "test-results"]);
let seen = 0;
function visit(dir: string): void {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory() && !skip.has(entry.name)) visit(path);
    else if (entry.isFile() && entry.name === "Cargo.lock") {
      const source = readFileSync(path, "utf8");
      if (!source.includes('name = "semio-os-flow-drawing"')) continue;
      const lock = TOML.parse(source) as { package: { name: string; dependencies?: string[] }[] };
      const rows = lock.package.filter(row => row.name === "semio-os-flow-drawing");
      if (rows.length !== 1 || rows[0]!.dependencies?.filter(dep => dep === "semio-framework-value-source-hold").length !== 1 || rows[0]!.dependencies?.filter(dep => dep === "semio-framework-job").length !== 1 || !lock.package.some(row => row.name === "semio-framework-job") || !lock.package.some(row => row.name === "semio-framework-value-source-hold")) throw Error(path);
      seen++;
    }
  }
}
visit(process.cwd());
if (seen !== 34) throw Error(`expected 34 records, found ${seen}`);
console.log(JSON.stringify({ seen, missing: 0 }));
