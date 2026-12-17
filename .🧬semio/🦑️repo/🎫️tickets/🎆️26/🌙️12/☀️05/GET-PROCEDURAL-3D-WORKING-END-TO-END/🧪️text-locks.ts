import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const skip = new Set(["target", "node_modules", ".cache", ".git", ".🧬semio", ".test-scratch", "test-results", "dist"]);
let checked = 0;
function visit(directory: string): void {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory() && !skip.has(entry.name)) visit(path);
    else if (entry.isFile() && entry.name === "Cargo.lock") {
      const source = readFileSync(path, "utf8");
      if (!source.includes('name = "semio-framework-2d-text"')) continue;
      const lock = Bun.TOML.parse(source) as { package: { name: string; dependencies?: string[] }[] };
      const text = lock.package.filter(item => item.name === "semio-framework-2d-text");
      if (text.length !== 1 || !["semio-framework-dsl-record", "semio-framework-dsl-record-derive", "semio-framework-pack-json"].every(name => text[0]!.dependencies?.includes(name) && lock.package.some(item => item.name === name))) throw new Error(`Missing text dependency in ${path}`);
      checked++;
    }
  }
}
visit(process.cwd());
if (!checked) throw new Error("No text locks found");
console.log(`Validated ${checked} text package lock entries`);
