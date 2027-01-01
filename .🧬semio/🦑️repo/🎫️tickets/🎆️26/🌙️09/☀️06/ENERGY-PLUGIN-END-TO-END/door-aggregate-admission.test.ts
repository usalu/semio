import {expect, test} from "bun:test";
import {parse as parseGraphql} from "graphql";
import {parse as parseProto} from "protobufjs";
import {join} from "node:path";
import {ANY} from "./acceptance/model.ts";

const root = join(ANY, "🧬️schema/🧬️mutations");
const read = (name: string) => Bun.file(join(root, name)).text();
const leaves = ["🛎️create", "🗝️delete"];

test("candidate create and delete retain reciprocal typed row ownership", async () => {
  const schemas = await Promise.all(leaves.map(async leaf => JSON.parse(await read(`🚪️door/${leaf}/🧬️schema/🔣️.json`))));
  const operations = schemas.map(schema => schema["x-semio-energy-operation"]);
  expect(operations.map(operation => operation.inverse)).toEqual(["DeleteDoor", "CreateDoor"]);
  expect(operations.map(operation => operation.row)).toEqual(["StateDoor", "StateDoor"]);
  expect(operations.map(operation => operation.collection)).toEqual(["doors", "doors"]);
  expect(operations[0].rules.map((rule: {kind: string}) => rule.kind)).toContain("door-implicit-placement");
});

test("in-memory aggregate JSON appends only the two existing leaf references", async () => {
  const aggregate = JSON.parse(await read("🔣️.json"));
  const original = JSON.stringify(aggregate.oneOf);
  const schemas = await Promise.all(leaves.map(async leaf => JSON.parse(await read(`🚪️door/${leaf}/🧬️schema/🔣️.json`))));
  const candidate = [...aggregate.oneOf, ...schemas.map(schema => ({$ref: schema.$id}))];
  expect(JSON.stringify(candidate.slice(0, -2))).toBe(original);
  expect(new Set(candidate.map(entry => entry.$ref)).size).toBe(candidate.length);
  expect(schemas.map(schema => schema.$id)).toEqual(expect.arrayContaining([expect.stringContaining("create-door"), expect.stringContaining("delete-door")]));
});

test("in-memory wire candidate reserves free tags and preserves prior fields", async () => {
  const original = await read("🛰️.proto");
  const anchor = "    ReplaceSurfaceWithApertures replace_surface_with_apertures = 942;";
  expect(original.split(anchor)).toHaveLength(2);
  const candidate = original.replace(anchor, `${anchor}\n    CreateDoor create_door = 950;\n    DeleteDoor delete_door = 951;`) + "\nmessage CreateDoor { uint32 id = 1; string name = 2; uint32 surface_id = 3; uint32 construction_id = 4; double area_m2 = 5; double height_m = 6; double sill_height_m = 7; repeated Vertex3 vertices_m = 8; optional uint32 index = 9; }\nmessage DeleteDoor { uint32 id = 1; }\n";
  const before = parseProto(original, {keepCase: true});
  const after = parseProto(candidate, {keepCase: true});
  const name = `${before.package}.EnergyModelMutation`;
  const oldType = before.root.lookupType(name), newType = after.root.lookupType(name);
  for (const field of oldType.fieldsArray) expect([newType.fields[field.name]?.id, newType.fields[field.name]?.type]).toEqual([field.id, field.type]);
  expect([newType.fields.create_door?.id, newType.fields.delete_door?.id]).toEqual([950, 951]);
});

test("in-memory GraphQL candidate preserves existing definitions and adds only two leaves", async () => {
  const original = await read("🔗️.graphql");
  const anchor = "  | DeleteGasMaterial\n";
  expect(original.split(anchor)).toHaveLength(2);
  const candidate = original.replace(anchor, `${anchor}  | CreateDoor\n  | DeleteDoor\n`) + "\ntype CreateDoor { id: Int! name: String! surfaceId: Int! constructionId: Int! areaM2: Float! heightM: Float! sillHeightM: Float! verticesM: [[Float!]!]! index: Int }\ntype DeleteDoor { id: Int! }\n";
  const before = parseGraphql(original), after = parseGraphql(candidate);
  expect(after.definitions.length).toBe(before.definitions.length + 2);
});
