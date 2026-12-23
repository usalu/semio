// 🔗️ Lists crates a changed Rust file names (`semio_*::`) that its owning package does not declare. Follows `#[path]` and `mod` from each crate root.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
const git = (glob, ...a) => execFileSync("git", [...a, "-z", "--", glob], { maxBuffer: 1 << 29 }).toString().split("\0").filter((f) => f && existsSync(f));
const changed = new Set([...git("*.rs", "diff", "--name-only", "HEAD"), ...git("*.rs", "ls-files", "-o", "--exclude-standard"), ...git("*Cargo.toml", "diff", "--name-only", "HEAD"), ...git("*Cargo.toml", "ls-files", "-o", "--exclude-standard")].map(path.normalize));
const crates = [];
for (const file of new Set(git("*Cargo.toml", "ls-files", "-co", "--exclude-standard"))) { try { const t = Bun.TOML.parse(readFileSync(file, "utf8")); if (t.package) crates.push([path.normalize(file), t]); } catch {} }
const known = new Set(crates.map(([, t]) => t.package.name.replaceAll("-", "_")));
const id = (o) => Object.keys(o ?? {}).map((k) => k.replaceAll("-", "_"));
const seen = new Map();
const read = (f) => { if (!seen.has(f)) seen.set(f, existsSync(f) ? readFileSync(f, "utf8").replace(/\/\/[^\n]*/g, "").replace(/"(?:[^"\\\n]|\\.)*"/g, (s, i, all) => (/path\s*=\s*$/.test(all.slice(Math.max(0, i - 12), i)) ? s : '""')) : ""); return seen.get(f); };
let bad = 0;
for (const [file, toml] of crates) {
  const dir = path.dirname(file); const roots = [];
  roots.push([path.normalize(path.join(dir, toml.lib?.path ?? "src/lib.rs")), false]);
  for (const t of toml.test ?? []) if (t.path) roots.push([path.normalize(path.join(dir, t.path)), true]);
  const targets = Object.values(toml.target ?? {});
  const main = new Set([...id(toml.dependencies), ...targets.flatMap((t) => id(t.dependencies)), (toml.lib?.name ?? toml.package.name).replaceAll("-", "_")]);
  const dev = new Set([...main, ...id(toml["dev-dependencies"]), ...targets.flatMap((t) => id(t["dev-dependencies"]))]);
  for (const [root, test] of roots) {
    const done = new Set(); const stack = [[root, test, true]];
    while (stack.length) {
      const [f, inTest, isRoot] = stack.pop(); if (done.has(f)) continue; done.add(f);
      const src = read(f); if (!src) continue;
      for (const m of src.matchAll(/((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;/g)) {
        const named = /path\s*=\s*"([^"]+)"/.exec(m[1])?.[1]; const t = inTest || /cfg\((?:all\()?test|testkit|testing/.test(m[1]);
        if (named) stack.push([path.normalize(path.join(path.dirname(f), named)), t, false]);
      }
      if (!changed.has(f) && !changed.has(file)) continue;
      const allowed = inTest || /#\[cfg\((?:all\(|any\()?(?:test|feature)/.test(src) ? dev : main; const missing = new Set();
      for (const m of src.matchAll(/(?<![\w:])(?:::)?(semio_\w+)::/g)) if (known.has(m[1]) && !allowed.has(m[1]) && !new RegExp(`(?:as|mod|extern crate)\\s+${m[1]}\\b`).test(src)) missing.add(m[1]);
      if (missing.size) { bad++; console.log(`${toml.package.name}: ${f}\n    ${[...missing].join(", ")}`); }
    }
  }
}
console.log("files with undeclared crates", bad);
