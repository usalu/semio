import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import fixture from "./🔣️.json" with { type: "json" };

const repository = resolve(import.meta.dir, "../../../../..");
const manifest = (path: string): any => Bun.TOML.parse(readFileSync(path, "utf8"));

function inherited(directory: string, name: string): string | undefined {
  for (let at = directory; at.startsWith(repository); at = dirname(at)) {
    const path = join(at, "Cargo.toml");
    const declared = existsSync(path) ? manifest(path).workspace?.dependencies?.[name]?.path : undefined;
    if (declared) return join(at, declared, "Cargo.toml");
  }
}

test("the raster component closure links no member crate a raster document cannot use", () => {
  const queue = [join(repository, fixture.root)], seen = new Set<string>(), packages = new Set<string>();
  while (queue.length) {
    const path = resolve(queue.pop()!);
    if (seen.has(path)) continue;
    seen.add(path);
    const data = manifest(path);
    packages.add(data.package.name);
    for (const table of [data, ...Object.values(data.target ?? {})] as any[]) for (const [name, spec] of Object.entries<any>(table.dependencies ?? {})) {
      const next = spec?.path ? join(dirname(path), spec.path, "Cargo.toml") : spec?.workspace ? inherited(dirname(path), name) : undefined;
      if (next) queue.push(next);
    }
  }
  expect(fixture.required.filter(name => !packages.has(name))).toEqual([]);
  expect(fixture.forbidden.filter(name => packages.has(name))).toEqual([]);
});
