/** 🛰️ The hand-kept protobuf and GraphQL twins carry every property of the snapshot and diff schemas. @see https://protobuf.dev/programming-guides/proto3/ */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { buildSchema, validateSchema } from "graphql";
import protobuf from "protobufjs";
import diffSchema from "../../🔣️.json";
import snapshotSchema from "../../../📸️snapshot/🔣️.json";
import cases from "./protobuf-coverage.json";

type Node = { [key: string]: any };
const documents: Record<string, Node> = { [diffSchema.$id]: diffSchema, [snapshotSchema.$id]: snapshotSchema };
const source = (path: string) => readFileSync(join(import.meta.dir, path), "utf8");
const load = (path: string, name: string) => protobuf.parse(source(path)).root.resolveAll().lookup(name) as protobuf.Namespace;
const pack = load("../../🛰️.proto", "semio.s.norm_product_data.iso16757.diff");
const snapshotPack = load("../../../📸️snapshot/🛰️.proto", "semio.s.norm_product_data.iso16757.snapshot");

function resolve(node: Node, home: Node): { node: Node; home: Node; name?: string } {
  if (typeof node.$ref === "string") {
    const [id, pointer] = node.$ref.split("#");
    const target = id === "" ? home : documents[id!]!;
    const path = pointer!.split("/").slice(1);
    const found = resolve(path.reduce((value: Node, key: string) => value[key], target), target);
    return { ...found, name: found.name ?? (path.length === 2 && path[0] === "$defs" ? path[1] : undefined) };
  }
  const union = (node.anyOf ?? node.oneOf) as Node[] | undefined;
  const present = union?.filter((branch) => branch.type !== "null");
  return present?.length === 1 ? resolve(present[0]!, home) : { node, home };
}

function gaps(name: string, node: Node, home: Node, seen: Set<string>, pack: protobuf.Namespace): string[] {
  if (seen.has(name)) return [];
  seen.add(name);
  const messageName = name.startsWith("Iso16757") ? name : `Iso16757${name}`;
  const type = pack.get(messageName);
  if (Array.isArray(node.enum)) return type instanceof protobuf.Enum && Object.keys(type.values).length === node.enum.length + 1 ? [] : [`${name}: enum`];
  if (!(type instanceof protobuf.Type)) return [`${name}: no message`];
  if (Array.isArray(node.oneOf) && type.oneofsArray.length === 1) return type.oneofsArray[0]!.fieldsArray.length === node.oneOf.length ? [] : [`${name}: union branches`];
  const missing: string[] = [];
  for (const [key, property] of Object.entries((node.properties ?? {}) as Node)) {
    const field = type.fields[key] ?? type.fields[key.replace(/_([a-z])/gu, (_, letter: string) => letter.toUpperCase())];
    if (field === undefined) { missing.push(`${name}.${key}`); continue; }
    let target = resolve(property, home);
    if (target.node.type === "array") target = resolve(target.node.items, target.home);
    else if (target.name === undefined && typeof target.node.additionalProperties === "object") target = resolve(target.node.additionalProperties, target.home);
    if (target.name !== undefined && (target.node.type === "object" || target.node.oneOf || target.node.enum) && field.resolvedType !== null) missing.push(...gaps(target.name, target.node, target.home, seen, pack));
    else if (target.name !== undefined && (target.node.type === "object" || target.node.oneOf)) missing.push(`${name}.${key}: scalar for ${target.name}`);
  }
  return missing;
}

test("protobuf diff twin has a field for every schema property, down to the embedded rows", () => {
  const seen = new Set<string>();
  expect(gaps("Iso16757Diff", diffSchema, diffSchema, seen, pack)).toEqual([]);
  expect(seen.size).toBeGreaterThan(50);
});

test("protobuf snapshot twin has a field for every schema property, with no section written as one string", () => {
  const seen = new Set<string>();
  expect(gaps("Iso16757Snapshot", snapshotSchema, snapshotSchema, seen, snapshotPack)).toEqual([]);
  expect(seen.size).toBeGreaterThan(40);
});

test("GraphQL snapshot and diff twins compose into one valid schema", () => {
  const twins = [source("../../../📸️snapshot/🔗️.graphql"), source("../../🔗️.graphql")];
  const schema = buildSchema(["scalar Long", "enum StateClass { ARTIFACT }", "directive @state(class: StateClass!) on FIELD_DEFINITION", "type Query { snapshot: Iso16757Snapshot diff: Iso16757Diff }", ...twins].join("\n"));
  expect(validateSchema(schema)).toEqual([]);
});

test("inserted rows, map entries and patches survive the protobuf wire", () => {
  const diff = pack.lookupType("Iso16757Diff");
  for (const row of cases) {
    const message = diff.fromObject(row.message);
    expect(diff.verify(message), row.id).toBeNull();
    expect(diff.toObject(diff.decode(diff.encode(message).finish()), { enums: String, longs: Number }), row.id).toEqual(row.message as Node);
  }
});
