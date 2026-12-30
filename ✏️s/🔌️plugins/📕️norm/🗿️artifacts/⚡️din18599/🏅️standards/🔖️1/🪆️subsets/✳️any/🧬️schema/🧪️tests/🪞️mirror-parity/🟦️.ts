/** 🪞️ The hand-kept Protobuf and GraphQL mirrors carry every record, field and mutation of their JSON schema; the twin projection of this norm is `off`, so no generator guards them.
 * @see ../../📸️snapshot/🔣️.json
 * @see ../../🔺️diff/🔣️.json
 * @see ../../🧬️mutations/🔣️.json */
import { expect, test } from "bun:test";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import protobuf from "protobufjs";

type Node = { $id?: string; title?: string; properties?: Record<string, unknown>; $defs?: Record<string, Node>; oneOf?: { $ref: string }[] };
const root = join(import.meta.dir, "../..");
const read = (facet: string, file: string): string => readFileSync(join(root, facet, file), "utf8");
const camel = (name: string): string => name.replace(/_([a-z0-9])/gu, (_, next: string) => next.toUpperCase());
const titles = new Map(readdirSync(join(root, "🧬️mutations")).map((leaf) => join(root, "🧬️mutations", leaf, "🧬️schema/🔣️.json")).filter((path) => existsSync(path)).map((path) => JSON.parse(readFileSync(path, "utf8")) as Node).map((leaf) => [leaf.$id!, leaf.title!]));

/** 🔎️ Field names per record of a mirror; Protobuf names read as their canonical JSON names. */
function records(text: string, keyword: "message" | "type"): Map<string, Set<string>> {
  const field = keyword === "message" ? /(\w+) = \d+;/gu : /(\w+): /gu;
  return new Map([...text.matchAll(new RegExp(`\\b${keyword} (\\w+) \\{([^}]*)\\}`, "gu"))].map(([, name, body]) => [name!, new Set([...body!.replace(/@\w+\([^)]*\)/gu, "").matchAll(field)].map((row) => keyword === "message" ? camel(row[1]!) : row[1]!))]));
}

const MIRRORS = [["🛰️.proto", "message"], ["🔗️.graphql", "type"]] as const;

for (const [file, keyword] of MIRRORS) {
  for (const facet of ["📸️snapshot", "🔺️diff"]) {
  test(`${facet} ${file} carries every schema field`, () => {
    const schema = JSON.parse(read(facet, "🔣️.json")) as Node;
    const mirror = records(read(facet, file), keyword);
    const absent = Object.entries({ ...schema.$defs, [schema.title!]: schema }).filter(([, node]) => node.properties !== undefined).flatMap(([name, node]) => Object.keys(node.properties!).filter((key) => !mirror.get(name)?.has(key)).map((key) => `${name}.${key}`));
    expect(absent).toEqual([]);
  });

  test(`${facet} ${file} keeps the schema's field order`, () => {
    const schema = JSON.parse(read(facet, "🔣️.json")) as Node;
    const mirror = records(read(facet, file), keyword);
    const declared = Object.entries({ ...schema.$defs, [schema.title!]: schema }).filter(([, node]) => node.properties !== undefined).map(([name, node]) => [name, Object.keys(node.properties!)]);
    expect(declared.map(([name]) => [name, [...mirror.get(name as string)!]])).toEqual(declared);
  });
  }

  test(`🧬️mutations ${file} carries exactly the schema's mutations`, () => {
    const kinds = (JSON.parse(read("🧬️mutations", "🔣️.json")) as Node).oneOf!.map((row) => titles.get(row.$ref)!);
    const text = read("🧬️mutations", file);
    const union = keyword === "message" ? [...text.match(/oneof kind \{([^}]*)\}/u)![1]!.matchAll(/(\w+) \w+ = \d+;/gu)].map((row) => row[1]!) : text.match(/union Din18599Mutation = ([^\n]*)/u)![1]!.split(" | ");
    expect(union).toEqual(kinds);
    expect(kinds.filter((kind) => !records(text, keyword).has(kind))).toEqual([]);
  });
}

test("the diff messages resolve every record against the snapshot messages", () => {
  const mirrors = new protobuf.Root();
  mirrors.define("semio.framework.store").add(new protobuf.Type("ArtifactChild"));
  for (const facet of ["📸️snapshot", "🔺️diff"]) protobuf.parse(read(facet, "🛰️.proto"), mirrors, { keepCase: true });
  mirrors.resolveAll();
  expect(mirrors.lookupType("semio.s.norm_energy.din18599.diff.Din18599ZonesInserted").fields.row!.resolvedType!.fullName).toBe(".semio.s.norm_energy.din18599.snapshot.ThermalZone");
});
