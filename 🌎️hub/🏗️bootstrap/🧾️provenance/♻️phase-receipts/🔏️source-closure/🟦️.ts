/** 🔏️ Source closure digest: the exact files a Cargo crate and its path dependencies can compile, hashed in byte order.
 * @see ../🧬️schema/🔣️.json
 */
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";

const SKIPPED = new Set(["target", "node_modules", ".git", "dist"]);
/** 🔗️ The files a Rust source pulls in by a string literal: `include_str!`, `include_bytes!` and `include!` (group 1) and `#[path = "…"]` module mounts (group 2), resolved against the directory of the source that names them, comments included.
 * @see https://doc.rust-lang.org/std/macro.include_str.html */
const RUST_FILE_REFERENCES = /\binclude(?:_str|_bytes)?!\s*\(\s*"([^"]+)"\s*\)|#\[\s*path\s*=\s*"([^"]+)"\s*\]/gu;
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

/** 🧱️ Hashes every file below the crate directory, below the directory of every source file its manifest names by `path` (a `[lib]` or `[[bin]]` above the package directory) and, transitively, below its path dependencies, plus every file those Rust sources `include_str!`, `include_bytes!`, `include!` or mount by `#[path]`, wherever it lies in the repository, together with the lockfile bytes. */
export function sourceClosureDigestV1(repoRoot: string, manifest: string, lockfile: string, checkpoint: () => void = () => {}): Readonly<{ digest: string; files: number }> {
  const root = resolve(repoRoot), rootManifest = join(root, "Cargo.toml");
  const rootText = existsSync(rootManifest) ? readFileSync(rootManifest, "utf8") : "";
  const directories = new Set<string>(), sources = new Set<string>(), pending = [resolve(root, manifest)];
  while (pending.length) {
    checkpoint();
    const path = pending.pop()!, directory = path.slice(0, path.lastIndexOf(sep));
    if (directories.has(directory)) continue;
    if (relative(root, directory).startsWith("..")) throw new Error(`source closure leaves the repository: ${directory}`);
    directories.add(directory);
    for (const dependency of cargoPathDependenciesV1(readFileSync(path, "utf8"), rootText)) {
      if (dependency.base === "manifest") { const source = resolve(directory, dependency.path); if (existsSync(source) && statSync(source).isFile()) sources.add(dirname(source)); }
      const next = resolve(dependency.base === "root" ? root : directory, dependency.path, "Cargo.toml");
      if (existsSync(next)) pending.push(next);
    }
  }
  const rows = new Map<string, string>(), scripts: string[] = [];
  const admit = (file: string): void => {
    if (relative(root, file).startsWith("..")) throw new Error(`source closure leaves the repository: ${file}`);
    const key = relative(root, file).split(sep).join("/");
    if (rows.has(key)) return;
    const bytes = readFileSync(file);
    rows.set(key, sha256(bytes));
    if (file.endsWith(".rs")) scripts.push(file);
  };
  const regular = (file: string): boolean => { try { return statSync(file).isFile(); } catch { return false; } };
  const walk = (directory: string): void => {
    checkpoint();
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const path = join(directory, entry.name);
      if (entry.isDirectory()) { if (!SKIPPED.has(entry.name)) walk(path); }
      else if ((entry.isFile() || entry.isSymbolicLink()) && regular(path) && !(entry.isSymbolicLink() && SKIPPED.has(entry.name))) admit(path);
    }
  };
  for (const directory of new Set([...directories, ...sources])) { if (relative(root, directory).startsWith("..")) throw new Error(`source closure leaves the repository: ${directory}`); walk(directory); }
  while (scripts.length) {
    checkpoint();
    const file = scripts.pop()!;
    for (const match of readFileSync(file, "utf8").matchAll(RUST_FILE_REFERENCES)) { const target = resolve(dirname(file), match[1] ?? match[2]!); if (regular(target)) admit(target); }
  }
  const unique = [...rows.entries()].sort((left, right) => utf8Order(left[0], right[0]));
  const lock = existsSync(resolve(root, lockfile)) ? sha256(readFileSync(resolve(root, lockfile))) : "absent";
  return Object.freeze({ digest: sha256(JSON.stringify({ lock, files: unique })), files: unique.length });
}
