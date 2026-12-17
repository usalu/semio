import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const root = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805");
const workspace = Bun.TOML.parse(readFileSync(`${root}/Cargo.toml`, "utf8")) as any;
const missing = new Set<string>();
const packages = new Map<string, string>();
for (const member of workspace.workspace.members) {
  const manifest = Bun.TOML.parse(readFileSync(`${root}/${member}/Cargo.toml`, "utf8")) as any;
  packages.set(manifest.package.name, member);
  for (const section of [manifest.dependencies, manifest["dev-dependencies"], manifest["build-dependencies"]])
    for (const [name, value] of Object.entries(section ?? {})) if ((value as any)?.workspace && !workspace.workspace.dependencies[name]) missing.add(name);
}
for (const name of [...missing].sort()) console.log(`${name}: ${packages.get(name) ?? "external or alias"}`);
