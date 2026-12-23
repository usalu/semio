// 🧷️ Checks every changed Cargo manifest: each path dependency names the crate it points at, each inherited one exists in its workspace.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
const git = (...a) => execFileSync("git", [...a, "-z", "--", "*Cargo.toml"], { maxBuffer: 1 << 29 }).toString().split("\0").filter((f) => f && existsSync(f));
const crates = new Map();
for (const file of new Set(git("ls-files", "-co", "--exclude-standard"))) {
  try { crates.set(path.normalize(path.dirname(file)), Bun.TOML.parse(readFileSync(file, "utf8"))); } catch (e) { console.log("PARSE", file, e.message); }
}
const workspaceOf = (dir) => {
  const named = crates.get(dir)?.package?.workspace;
  if (named) return path.normalize(path.join(dir, named));
  for (let at = path.dirname(dir); ; at = path.dirname(at)) { if (crates.get(at)?.workspace) return at; if (at === ".") return undefined; }
};
let bad = 0;
for (const file of new Set([...git("diff", "--name-only", "HEAD"), ...git("ls-files", "-o", "--exclude-standard")])) {
  const dir = path.normalize(path.dirname(file)); const toml = crates.get(dir); if (!toml) continue;
  const shared = crates.get(workspaceOf(dir))?.workspace?.dependencies ?? {};
  for (const section of ["dependencies", "dev-dependencies", "build-dependencies"]) for (const [key, value] of Object.entries(toml[section] ?? {})) {
    if (typeof value !== "object") continue;
    if (value.workspace) { if (!(key in shared)) { bad++; console.log("NOT IN WORKSPACE", file, section, key); } }
    else if (value.path) {
      const target = path.normalize(path.join(dir, value.path)); const found = crates.get(target)?.package?.name;
      if (found !== (value.package ?? key)) { bad++; console.log("WRONG PATH", file, key, "->", found, value.path); }
    }
  }
}
console.log("bad", bad);
