#!/usr/bin/env repo
import { existsSync, readFileSync } from "node:fs";
import { join, normalize, resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
const hubRoot = join(root, "🌎️hub");
const parse = (path: string) => Bun.TOML.parse(readFileSync(path, "utf8")) as any;
const hub = parse(join(hubRoot, "Cargo.toml"));
const shared = hub.workspace.dependencies as Record<string, any>;
const seen = new Set<string>();
const missing = new Map<string, Set<string>>();
const tables = (manifest: any): Record<string, any>[] => [
  ...["dependencies", "dev-dependencies", "build-dependencies"].map(key => manifest[key] ?? {}),
  ...Object.values<any>(manifest.target ?? {}).flatMap(target => ["dependencies", "dev-dependencies", "build-dependencies"].map(key => target[key] ?? {})),
];

function visit(directory: string): void {
  const path = join(normalize(directory), "Cargo.toml");
  if (seen.has(path) || !existsSync(path)) return;
  seen.add(path);
  for (const table of tables(parse(path))) {
    for (const [name, spec] of Object.entries<any>(table)) {
      if (typeof spec !== "object") continue;
      if (spec.workspace) {
        if (!(name in shared)) missing.set(name, (missing.get(name) ?? new Set()).add(path));
        else if (shared[name].path) visit(join(hubRoot, shared[name].path));
      } else if (spec.path) visit(join(directory, spec.path));
    }
  }
}

for (const member of hub.workspace.members as string[]) visit(join(hubRoot, member));
for (const spec of Object.values<any>(shared)) if (spec.path) visit(join(hubRoot, spec.path));
console.log(`${seen.size} manifests`);
for (const [name, paths] of [...missing].sort()) console.log(`MISSING ${name} ${paths.size} ${[...paths][0]!.slice(root.length)}`);
