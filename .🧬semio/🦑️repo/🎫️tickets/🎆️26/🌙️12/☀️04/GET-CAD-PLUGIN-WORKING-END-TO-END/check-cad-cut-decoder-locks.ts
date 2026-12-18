import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const root = resolve(process.argv[2] ?? ".");
const decode = "semio-framework-value-native-decoding";
const retirement = decode + "-retirement";
const physical = "semio-framework-value-control-physical";
for (const name of ["Cargo.lock", "🧰️framework/Cargo.lock", "🌎️hub/Cargo.lock"]) {
  const text = await readFile(join(root, name), "utf8");
  const lock = Bun.TOML.parse(text) as { package: Array<{ name: string; version: string; dependencies?: string[] }> };
  const map = (name: string) => lock.package.filter(row => row.name === name).map(row =>
    ({ version: row.version, dependencies: row.dependencies ?? [] }));
  const parent = map(decode), trait = map(retirement);
  const valid = parent.length === 1 && trait.length === 1 && parent[0]?.dependencies.includes(retirement)
    && trait[0]?.dependencies.length === 1 && trait[0]?.dependencies[0] === physical;
  console.log(JSON.stringify({ file: name, valid, parentRetirementEdge: parent[0]?.dependencies.includes(retirement), trait }));
  if (!valid) process.exitCode = 1;
}
