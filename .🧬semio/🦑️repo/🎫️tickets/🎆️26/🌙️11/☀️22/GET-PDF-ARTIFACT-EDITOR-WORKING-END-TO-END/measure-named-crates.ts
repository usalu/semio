/** 📏️ Prints the repository's own limit measurement of the named crates: `bun measure-named-crates.ts <crate name …>`. */
import { readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { limitsMeasureCrateV1, limitsReadCrateV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const names = new Set(process.argv.slice(2));
const listed = Bun.spawnSync(["git", "-c", "core.quotepath=off", "ls-files", "-co", "--exclude-standard", "-z", "--", "*Cargo.toml"], { cwd: root }).stdout.toString().split("\0");
for (const manifest of listed.filter(path => path && !path.includes("🎫️tickets"))) {
  let name: string | undefined;
  try { name = /^name\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root, manifest), "utf8"))?.[1]; } catch { continue; }
  if (!name || !names.has(name)) continue;
  names.delete(name);
  const crate = limitsReadCrateV1(root, relative(root, resolve(root, manifest)));
  const closure = crate && await limitsMeasureCrateV1(root, crate, { kinds: ["lib", "bin", "build"], deferCompilerGenerated: false });
  if (!crate || !closure) { console.log(`${name}: not measurable`); continue; }
  const row = [["lines", closure.lines, crate.boundary.maxActiveLines], ["bytes", closure.physical.bytes.value, crate.boundary.maxSourceBytes], ["files", closure.physical.files.value, crate.boundary.maxSourceFiles]] as const;
  console.log(`${name}: ${row.map(([axis, value, limit]) => `${axis} ${value}/${limit} (${(100 * value / limit).toFixed(1)}%)`).join(", ")}`);
}
if (names.size) console.log(`not found: ${[...names].join(", ")}`);
