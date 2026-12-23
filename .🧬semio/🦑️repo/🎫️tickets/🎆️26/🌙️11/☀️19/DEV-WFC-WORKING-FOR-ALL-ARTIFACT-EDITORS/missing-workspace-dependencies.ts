/** 🧭️ Lists every inherited Cargo dependency whose own workspace root does not declare it. https://doc.rust-lang.org/cargo/reference/workspaces.html */
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, normalize } from "node:path";
const listed = Bun.spawnSync(["git", "ls-files", "-co", "--exclude-standard", "-z", "--", "*Cargo.toml"]).stdout.toString().split("\0");
const manifests = new Map<string, any>();
for (const file of new Set(listed)) {
  if (!file || file.includes("🎫") || !existsSync(file)) continue;
  try { manifests.set(dirname(file), Bun.TOML.parse(readFileSync(file, "utf8"))); } catch (error) { console.log("BAD", file, String(error).slice(0, 120)); }
}
const roots = new Map([...manifests].filter(([, manifest]) => manifest.workspace).map(([folder, manifest]) => [folder, manifest.workspace.dependencies ?? {}]));
const rootOf = (folder: string, manifest: any): string | null => {
  if (manifest.package?.workspace) return normalize(join(folder, manifest.package.workspace)).replace(/\/$/, "");
  for (let at = folder; ; at = dirname(at)) { if (roots.has(at)) return at; if (at === "." || at === "/") return null; }
};
const missing = new Map<string, string[]>();
for (const [folder, manifest] of manifests) {
  const root = rootOf(folder, manifest);
  for (const scope of [manifest, ...Object.values<any>(manifest.target ?? {})])
    for (const kind of ["dependencies", "dev-dependencies", "build-dependencies"])
      for (const [name, value] of Object.entries<any>(scope[kind] ?? {}))
        if (value?.workspace === true && !(name in (roots.get(root ?? "") ?? {}))) missing.set(`${root} | ${name}`, [...(missing.get(`${root} | ${name}`) ?? []), folder]);
}
console.log(manifests.size, "manifests", roots.size, "workspaces", missing.size, "missing");
for (const [key, folders] of missing) console.log(key, "|", folders.length, "|", folders[0]);
