/** 🧬️ GraphQL and proto describe every JSON mutation payload with the same names; graphql-js and protobufjs read them, Ajv checks the refusal fixture. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import { readFileSync, readdirSync, existsSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { Kind, parse } from "graphql";
import protobuf from "protobufjs";
import union from "../../🧬️mutations/🔣️.json" with { type: "json" };
import fixture from "../../../🧪️tests/🧫️fixtures/🚫️mutation-rejections/🔣️.json" with { type: "json" };

const root = join(import.meta.dir, "../../🧬️mutations");
type Leaf = { title: string; required: string[]; properties: Record<string, unknown> };
const leaves = new Map<string, Leaf>(
  readdirSync(root)
    .map((name) => join(root, name, "🧬️schema", "🔣️.json"))
    .filter((path) => existsSync(path))
    .map((path) => JSON.parse(readFileSync(path, "utf8")) as Leaf)
    .map((leaf) => [leaf.title, leaf]),
);
const kinds = union.oneOf.map((variant) => variant.required[0]!);
const camel = (name: string): string => name.replace(/_(.)/g, (_, letter: string) => letter.toUpperCase());

test("all eighteen kinds have a JSON leaf", () => {
  assert.equal(kinds.length, 18);
  assert.deepEqual([...leaves.keys()].sort(), [...kinds].sort());
});

test("GraphQL carries the same kinds, field names and requiredness", () => {
  const definitions = parse(readFileSync(join(root, "🔗️.graphql"), "utf8")).definitions;
  const members = definitions.flatMap((node) => (node.kind === Kind.UNION_TYPE_DEFINITION ? (node.types ?? []).map((type) => type.name.value) : []));
  assert.deepEqual(members, kinds);
  for (const kind of kinds) {
    const type = definitions.find((node) => node.kind === Kind.OBJECT_TYPE_DEFINITION && node.name.value === kind);
    assert.ok(type?.kind === Kind.OBJECT_TYPE_DEFINITION, kind);
    const fields = type.fields ?? [];
    assert.deepEqual(fields.map((field) => field.name.value), Object.keys(leaves.get(kind)!.properties), kind);
    assert.deepEqual(fields.filter((field) => field.type.kind === Kind.NON_NULL_TYPE).map((field) => field.name.value).sort(), [...leaves.get(kind)!.required].sort(), kind);
  }
});

test("proto carries the same kinds, field names and requiredness", () => {
  const parsed = protobuf.parse(readFileSync(join(root, "🛰️.proto"), "utf8"), { keepCase: true });
  const scope = parsed.root.lookup(parsed.package!) as protobuf.Namespace;
  const oneof = (scope.lookup("GisMapMutation") as protobuf.Type).fieldsArray;
  assert.deepEqual(oneof.map((field) => field.options?.json_name), kinds);
  assert.deepEqual(oneof.map((field) => field.type), kinds);
  for (const kind of kinds) {
    const fields = (scope.lookup(kind) as protobuf.Type).fieldsArray;
    assert.deepEqual(fields.map((field) => camel(field.name)), Object.keys(leaves.get(kind)!.properties), kind);
    assert.deepEqual(fields.filter((field) => !field.options?.proto3_optional).map((field) => camel(field.name)).sort(), [...leaves.get(kind)!.required].sort(), kind);
  }
});

test("leaf schemas refuse the payloads the fixture marks as unrepresentable", () => {
  const ajv = new Ajv({ strict: false });
  const validators = new Map(kinds.map((kind) => [kind, ajv.compile(leaves.get(kind)!)]));
  for (const { name, mutation, schemaValid } of fixture.cases) {
    const [kind, payload] = Object.entries(mutation)[0]!;
    assert.equal(validators.get(kind)!(payload), schemaValid, name);
  }
});
