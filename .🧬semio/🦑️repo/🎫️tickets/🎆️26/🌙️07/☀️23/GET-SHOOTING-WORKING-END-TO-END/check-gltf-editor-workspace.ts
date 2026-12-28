import { deepStrictEqual } from "node:assert";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { parse } from "smol-toml";
import fixture from "./gltf-editor-workspace-cases.json" with { type: "json" };

const [workspace, manifest] = await Promise.all(
  [fixture.workspace, fixture.manifest].map(async (path) => parse(await readFile(path, "utf8"))),
);
const owner = manifest.package as { name: string };
const library = manifest.lib as { path: string };
const shared = (workspace.workspace as { dependencies: Record<string, unknown> }).dependencies;
const unresolved = ["dependencies", "dev-dependencies", "build-dependencies"].flatMap((group) =>
  Object.entries(manifest[group] as Record<string, { workspace?: boolean }> | undefined ?? {})
    .filter(([name, dependency]) => dependency?.workspace && !Object.hasOwn(shared, name))
    .map(([name]) => name),
).sort();
const source = await readFile(resolve(dirname(fixture.manifest), library.path), "utf8");
const modules = [...source.matchAll(/^pub mod (\w+) \{/gm)].map((match) => match[1]);
deepStrictEqual(owner.name, fixture.package);
deepStrictEqual(modules.filter((name) => fixture.inlineModules.includes(name)), fixture.inlineModules);
deepStrictEqual(unresolved, fixture.expectedMissingInherited);
console.log("GLTF editor workspace dependencies and inlined editor modules verified.");
