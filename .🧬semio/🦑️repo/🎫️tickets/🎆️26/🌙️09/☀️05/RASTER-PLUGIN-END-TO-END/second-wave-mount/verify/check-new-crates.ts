/** 🆕️ For every crate the mount adds to r5: its workspace membership, lock entry and build-owner row. */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, normalize, relative } from "node:path";

const [root, base] = ["/private/tmp/r5", "/private/tmp/r5-newbase"];
const found: string[] = [];
const walk = (folder: string): void => {
  for (const entry of readdirSync(join(root, folder), { withFileTypes: true })) {
    if (entry.isDirectory()) { if (!["node_modules", "target", "🗑️generated"].includes(entry.name)) walk(join(folder, entry.name)); }
    else if (entry.name === "Cargo.toml" && !existsSync(join(base, folder, entry.name))) found.push(join(folder, entry.name));
  }
};
walk("✏️s");
walk("🧰️framework");
const toml = (path: string): any => Bun.TOML.parse(readFileSync(join(root, path), "utf8"));
const owners = readFileSync(join(root, "📋️build-owners.json"), "utf8");
for (const manifest of found) {
  const data = toml(manifest), name = data.package.name;
  let workspace = data.package.workspace ? normalize(join(dirname(manifest), data.package.workspace, "Cargo.toml")) : "";
  for (let folder = dirname(dirname(manifest)); !workspace; folder = dirname(folder)) if (existsSync(join(root, folder, "Cargo.toml")) && toml(join(folder, "Cargo.toml")).workspace) workspace = join(folder, "Cargo.toml");
  const member = (toml(workspace).workspace.members as string[]).some((row) => normalize(join(dirname(workspace), row)) === dirname(manifest));
  const lock = readFileSync(join(root, dirname(workspace), "Cargo.lock"), "utf8").includes(`name = "${name}"\n`);
  console.log(`${name} | ${relative(".", workspace)} | member=${member} lock=${lock} owner=${owners.includes(dirname(dirname(dirname(manifest)))) || owners.includes(manifest) || owners.includes(name)}`);
}
