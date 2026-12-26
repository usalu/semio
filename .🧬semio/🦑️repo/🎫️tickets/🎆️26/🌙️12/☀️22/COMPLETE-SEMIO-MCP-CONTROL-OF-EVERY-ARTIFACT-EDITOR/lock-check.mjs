// 🔒️ Every dependency a local package of the four lock files used tonight declares is named in its lock entry, so a --locked build
// resolves. Read only. Run with Bun: <bun> lock-check.mjs <copy>; prints one line per gap and exits 1 when there is one.
import { readFileSync, readdirSync, existsSync } from "node:fs";
import { join } from "node:path";

const copy = process.argv[2];
const locks = ["", "🌎️hub", "🌎️hub/🧩️compositions/🪵️sourcing", "✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural"];
const toml = (path) => (existsSync(path) ? Bun.TOML.parse(readFileSync(path, "utf8")) : {});
const manifests = new Map();
const aliases = new Map();
const walk = (directory) => {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (entry.isDirectory() && !["node_modules", "target", ".cache", ".git"].includes(entry.name)) walk(join(directory, entry.name));
    else if (entry.name === "Cargo.toml") {
      try {
        const data = toml(join(directory, entry.name));
        for (const [key, value] of Object.entries(data.workspace?.dependencies ?? {})) if (value.package) aliases.set(key, (aliases.get(key) ?? new Set()).add(value.package));
        if (data.package && !manifests.has(data.package.name)) manifests.set(data.package.name, data);
      } catch {}
    }
  }
};
for (const folder of ["🧰️framework", "🌎️hub", "✏️s"]) walk(join(copy, folder));
const gaps = [];
for (const workspace of locks) {
  const shared = { ...toml(join(copy, "Cargo.toml")).workspace?.dependencies, ...toml(join(copy, workspace, "Cargo.toml")).workspace?.dependencies };
  for (const entry of toml(join(copy, workspace, "Cargo.lock")).package ?? []) {
    const manifest = manifests.get(entry.name);
    if (entry.source || !manifest) continue;
    const listed = new Set((entry.dependencies ?? []).map((row) => row.split(" ")[0]));
    for (const table of [manifest, ...Object.values(manifest.target ?? {})])
      for (const kind of ["dependencies", "build-dependencies"])
        for (const [key, value] of Object.entries(table[kind] ?? {})) {
          let spec = typeof value === "object" ? value : {};
          if (spec.workspace) spec = typeof shared[key] === "object" ? shared[key] : {};
          const name = spec.package ?? key;
          if (!spec.optional && !(typeof value === "object" && value.optional) && name !== entry.name && !listed.has(name) && !(spec.package === undefined && [...(aliases.get(key) ?? [])].some((alias) => listed.has(alias)))) gaps.push(`lock ${workspace || "."}/Cargo.lock: ${entry.name} lacks ${name}`);
        }
  }
}
if (gaps.length) console.log(gaps.join("\n"));
process.exit(gaps.length ? 1 : 0);
