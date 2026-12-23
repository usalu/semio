import { readFileSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { check } from "./check-deps.ts";
const RASTER = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster";
const NEW = new Set(["semio-framework-pixels-export-scale", "semio-framework-pixels-colour", "semio-framework-pixels-layer-style", "semio-framework-pixels-layer-style-render", "semio-framework-ui-row-thumbnail", "semio-s-artifact-raster-raster-merge-set", "semio-s-artifact-raster-raster-opaque-coverage", "semio-s-artifact-raster-raster-editor-commands-3"]);
const EXTRA = new Map([["semio-framework-surface-paint", ["semio-framework-pack-json"]], ["semio-s-artifact-raster-raster-command-tests", ["semio-framework-trace"]]]);
const manifests = new Map<string, string>(), members = new Map<string, Set<string>>();
for (const [lock, base] of [["Cargo.lock", "."], ["🧰️framework/Cargo.lock", "🧰️framework"], [`${RASTER}/Cargo.lock`, RASTER]]) {
  const set = new Set<string>(); members.set(lock!, set);
  const root = Bun.TOML.parse(readFileSync(join(base!, "Cargo.toml"), "utf8")) as any;
  const queue: [string, boolean][] = root.workspace.members.filter((m: string) => !m.includes("*")).map((m: string) => [join(base!, m, "Cargo.toml"), true]);
  const seen = new Set<string>();
  while (queue.length) {
    const [path, member] = queue.pop()!;
    if (seen.has(path)) continue; seen.add(path);
    let row; try { row = check(path); } catch { continue; }
    manifests.set(row.m.package.name, path);
    if (member) set.add(row.m.package.name);
    for (const dep of row.out.values()) if (dep.path) queue.push([dep.path, false]);
  }
}
for (const [lock, mine] of members) {
  const text = readFileSync(lock, "utf8");
  const [head, ...rest] = text.split("\n[[package]]\n");
  const entries = rest.map((body) => ({ name: /^name = "([^"]+)"/.exec(body)![1]!, body: body.replace(/\n+$/, "") }));
  const has = (name: string) => entries.some((e) => e.name === name);
  const log: string[] = [];
  const addDep = (entry: { name: string; body: string }, dep: string) => {
    const block = /\ndependencies = \[\n([\s\S]*?)\n\]/.exec(entry.body);
    const lines = block ? block[1]!.split("\n") : [];
    if (lines.some((l) => l === ` "${dep}",` || l.startsWith(` "${dep} `))) return;
    lines.push(` "${dep}",`); lines.sort((a, b) => (a.slice(2, -2) < b.slice(2, -2) ? -1 : 1));
    const next = `\ndependencies = [\n${lines.join("\n")}\n]`;
    entry.body = block ? entry.body.replace(block[0], () => next) : entry.body + next;
    log.push(`${entry.name} -> ${dep}`);
    if (!has(dep)) create(dep);
  };
  const create = (name: string) => {
    const path = manifests.get(name);
    if (!path) return void log.push(`NO MANIFEST ${name} (registry crate missing from this lock)`);
    const row = check(path);
    const entry = { name, body: `name = "${name}"\nversion = "0.1.0"` };
    const at = entries.findIndex((e) => e.name > name);
    entries.splice(at < 0 ? entries.length : at, 0, entry);
    log.push(`+package ${name}`);
    for (const dep of row.out.values()) if (!dep.dev || mine.has(name)) addDep(entry, dep.name);
  };
  for (const entry of [...entries]) {
    const path = manifests.get(entry.name);
    if (!path || /\nsource = /.test(entry.body)) continue;
    for (const dep of check(path).out.values()) if ((NEW.has(dep.name) || NEW.has(entry.name) || EXTRA.get(entry.name)?.includes(dep.name)) && (!dep.dev || mine.has(entry.name))) addDep(entry, dep.name);
  }
  for (const name of NEW) if (mine.has(name) && !has(name)) create(name);
  writeFileSync(lock, [head, ...entries.map((e) => e.body + "\n")].join("\n[[package]]\n"));
  console.log(lock, log.length, "\n  " + log.join("\n  "));
}
