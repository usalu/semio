import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";

type Node = { readonly properties?: Record<string, Node>; readonly items?: Node; readonly oneOf?: readonly Node[]; readonly anyOf?: readonly Node[]; readonly $ref?: string; readonly definitions?: Record<string, Node>; readonly $defs?: Record<string, Node>; readonly "x-semio-ui"?: { readonly valueSource?: { readonly snapshot: string; readonly argument?: string } } };

const artifacts = join(import.meta.dirname, "../../🗿️artifacts");
const named = (folder: string, name: string): string => join(folder, readdirSync(folder).find((entry) => entry.replace(/^[^a-z0-9]+/u, "") === name)!);
const schemaOf = (artifact: string): string => join(named(artifacts, artifact), "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
const read = (file: string): Node => JSON.parse(readFileSync(file, "utf8")) as Node;

const sourcesOf = (node: Node, found: [string, string][] = []): [string, string][] => {
  for (const [name, property] of Object.entries(node.properties ?? {})) {
    const source = property["x-semio-ui"]?.valueSource;
    if (source) found.push([source.argument ?? name, source.snapshot]);
    sourcesOf(property, found);
  }
  for (const branch of node.oneOf ?? []) sourcesOf(branch, found);
  return found;
};

const resolves = (root: Node, node: Node, tokens: readonly string[]): boolean => {
  if (node.$ref?.startsWith("#/")) return resolves(root, (root.definitions ?? root.$defs)![node.$ref.split("/").at(-1)!]!, tokens);
  const branches = node.oneOf ?? node.anyOf;
  if (branches?.some((branch) => resolves(root, branch, tokens))) return true;
  const [token, ...rest] = tokens;
  if (token === undefined) return !node.properties && !node.items;
  const next = /^\{.+\}$/u.test(token) ? node.items : node.properties?.[token];
  return next !== undefined && resolves(root, next, rest);
};

describe("present values of the wfc command forms", () => {
  it.each(Object.entries(fixture.artifacts))("%s declares a source for every value its forms present, and each resolves in the snapshot", (artifact, commands) => {
    const schema = schemaOf(artifact);
    const snapshot = read(join(named(schema, "snapshot"), "🔣️.json"));
    const mutations = named(schema, "mutations");
    for (const [command, sources] of Object.entries(commands)) {
      const declared = sourcesOf(read(join(named(mutations, command), "🧬️schema/🔣️.json")));
      expect(Object.fromEntries(declared), command).toEqual(sources);
      expect(declared.filter(([, pointer]) => !resolves(snapshot, snapshot, pointer.split("/").slice(1))), command).toEqual([]);
    }
  });

  it.each(fixture.unresolved)("reports the pointer %s, which names nothing in the snapshot", (pointer) => {
    const snapshot = read(join(named(schemaOf("bitmap"), "snapshot"), "🔣️.json"));
    expect(resolves(snapshot, snapshot, pointer.split("/").slice(1))).toBe(false);
  });
});
