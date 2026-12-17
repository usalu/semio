import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const root = resolve("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d");
const workspace = Bun.TOML.parse(readFileSync(`${root}/Cargo.toml`, "utf8")) as any;
const missing = new Set<string>();
for (const member of workspace.workspace.members) {
  const manifest = Bun.TOML.parse(readFileSync(`${root}/${member}/Cargo.toml`, "utf8")) as any;
  for (const section of [manifest.dependencies, manifest["dev-dependencies"], manifest["build-dependencies"]])
    for (const [name, value] of Object.entries(section ?? {})) if ((value as any)?.workspace && !workspace.workspace.dependencies[name]) missing.add(name);
}
console.log([...missing].sort().join("\n"));
