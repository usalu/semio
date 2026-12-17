import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";

const workspace = process.cwd();
const metadata = spawnSync("cargo", ["metadata", "--offline", "--no-deps", "--format-version", "1",
  "--manifest-path", "🧰️framework/Cargo.toml"], { encoding: "utf8", maxBuffer: 32 * 1024 * 1024 });
if (metadata.error) throw metadata.error;
if (metadata.status !== 0) throw new Error(metadata.stderr);

const { packages } = JSON.parse(metadata.stdout);
const scopes = ["/📡️replication/📡️wire/", "/🧵️job/⏱️context/"];
const selected = packages.filter(pkg => scopes.some(scope => pkg.manifest_path.includes(scope)));
const normalize = name => name.replaceAll("-", "_");
const external = /^(?:pub(?:\([^)]*\))?\s+)?use\s+(semio_[a-z0-9_]+)\s*(?:::|\s|;)/gmu;
const pathModule = /^#\[path\s*=\s*"([^"]+)"\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+[a-z0-9_]+\s*;/gmu;
const ordinaryModule = /^(?:pub(?:\([^)]*\))?\s+)?mod\s+([a-z0-9_]+)\s*;/gmu;
const candidates = [];
let files = 0;
for (const pkg of selected) {
  const dependencies = new Set([normalize(pkg.name), ...pkg.dependencies.filter(row => row.kind !== "dev").map(row => normalize(row.rename ?? row.name))]);
  const seen = new Set();
  const pending = pkg.targets.filter(target => target.kind.includes("lib")).map(target => target.src_path);
  while (pending.length) {
    const file = pending.pop();
    if (seen.has(file)) continue;
    seen.add(file);
    files++;
    const source = readFileSync(file, "utf8");
    const directory = dirname(file);
    for (const match of source.matchAll(external)) {
      if (!dependencies.has(match[1])) candidates.push({ package: pkg.name, file: relative(workspace, file), module: match[1] });
    }
    for (const match of source.matchAll(pathModule)) {
      const child = resolve(directory, match[1]);
      if (existsSync(child)) pending.push(child);
    }
    for (const match of source.matchAll(ordinaryModule)) {
      const child = [resolve(directory, match[1] + ".rs"), resolve(directory, match[1], "mod.rs")].find(existsSync);
      if (child) pending.push(child);
    }
  }
}
console.log(JSON.stringify({ packages: selected.length, files, candidates }));
