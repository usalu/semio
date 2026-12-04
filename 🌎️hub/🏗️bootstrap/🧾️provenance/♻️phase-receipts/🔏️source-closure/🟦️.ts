/** 🔏️ Source closure digest: the exact files a Cargo crate and its path dependencies can compile, hashed in byte order.
 * @see ../🧬️schema/🔣️.json
 */
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";

const SKIPPED = new Set(["target", "node_modules", ".git", "dist"]);
const sha256 = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const utf8Order = (left: string, right: string) => Buffer.compare(Buffer.from(left), Buffer.from(right));

/** 🧭️ Reads the `path = "…"` dependencies of one manifest; `workspace = true` entries resolve through the root `[workspace.dependencies]` table. */
export function cargoPathDependenciesV1(manifestText: string, rootManifestText: string): readonly Readonly<{ path: string; base: "manifest" | "root" }>[] {
  const direct = [...manifestText.matchAll(/path\s*=\s*"([^"]+)"/gu)].map(match => ({ path: match[1]!, base: "manifest" as const }));
  const inherited = [...manifestText.matchAll(/^\s*([A-Za-z0-9_-]+)\s*=\s*\{[^}\n]*workspace\s*=\s*true/gmu)].map(match => match[1]!);
  const unmatched = (manifestText.match(/workspace\s*=\s*true/gu) ?? []).length > inherited.length;
  const rooted = [...rootManifestText.matchAll(/^\s*([A-Za-z0-9_-]+)\s*=\s*\{[^}\n]*path\s*=\s*"([^"]+)"/gmu)].filter(match => unmatched || inherited.includes(match[1]!)).map(match => ({ path: match[2]!, base: "root" as const }));
  return [...direct, ...rooted].sort((left, right) => utf8Order(left.base + left.path, right.base + right.path));
}

/** 🧱️ Hashes every file below the crate directory and, transitively, below its path dependencies, together with the lockfile bytes. */
export function sourceClosureDigestV1(repoRoot: string, manifest: string, lockfile: string, checkpoint: () => void = () => {}): Readonly<{ digest: string; files: number }> {
  const root = resolve(repoRoot), rootManifest = join(root, "Cargo.toml");
  const rootText = existsSync(rootManifest) ? readFileSync(rootManifest, "utf8") : "";
  const directories = new Set<string>(), pending = [resolve(root, manifest)];
  while (pending.length) {
    checkpoint();
    const path = pending.pop()!, directory = path.slice(0, path.lastIndexOf(sep));
    if (directories.has(directory)) continue;
    if (relative(root, directory).startsWith("..")) throw new Error(`source closure leaves the repository: ${directory}`);
    directories.add(directory);
    for (const dependency of cargoPathDependenciesV1(readFileSync(path, "utf8"), rootText)) {
      const next = resolve(dependency.base === "root" ? root : directory, dependency.path, "Cargo.toml");
      if (existsSync(next)) pending.push(next);
    }
  }
  const rows: [string, string][] = [];
  const walk = (directory: string): void => {
    checkpoint();
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      if (entry.isDirectory() && !SKIPPED.has(entry.name)) walk(join(directory, entry.name));
      else if (entry.isFile() || (entry.isSymbolicLink() && statSync(join(directory, entry.name)).isFile())) rows.push([relative(root, join(directory, entry.name)).split(sep).join("/"), sha256(readFileSync(join(directory, entry.name)))]);
    }
  };
  for (const directory of directories) walk(directory);
  const unique = [...new Map(rows).entries()].sort((left, right) => utf8Order(left[0], right[0]));
  const lock = existsSync(resolve(root, lockfile)) ? sha256(readFileSync(resolve(root, lockfile))) : "absent";
  return Object.freeze({ digest: sha256(JSON.stringify({ lock, files: unique })), files: unique.length });
}
