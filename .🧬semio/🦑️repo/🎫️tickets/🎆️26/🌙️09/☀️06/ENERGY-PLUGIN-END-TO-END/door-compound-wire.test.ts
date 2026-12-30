import {expect, test} from "bun:test";
import Ajv from "ajv";
import {applyPatch, parsePatch} from "diff";
import {buildASTSchema, isEnumType, isObjectType, parse as parseGraphql} from "graphql";
import {parse as parseProtobuf} from "protobufjs";
import {join, relative} from "node:path";
import {ANY} from "./acceptance/model.ts";

const entity = "🧱️surface/🪟️compound-vertices";
const root = join(ANY, "🧬️schema/🧬️mutations");
const fixture = join(ANY, "🧪️tests/🧫️fixtures/🧬️mutations", entity, "✅️moves/🦠️mutation/🔣️.json");
const drafts = await Promise.all(["door-compound-schema-draft.patch", "door-compound-wire.patch"].map(async name => {
  const file = Bun.file(join(import.meta.dir, name));
  return await file.exists() ? parsePatch(await file.text()) : [];
}));

async function proposed(path: string): Promise<string> {
  let contents = await Bun.file(path).text();
  const file = relative(process.cwd(), path).split("\\").join("/");
  for (const draft of drafts) {
    const change = draft.find(patch => patch.newFileName === "b/" + file);
    if (!change) continue;
    const result = applyPatch(contents, change, {fuzzFactor: 0});
    if (result === false) throw Error(`Draft no longer applies to ${file}`);
    contents = result;
  }
  return contents;
}

test("compound JSON declares the family and preserves the existing canonical window move", async () => {
  const schema = JSON.parse(await proposed(join(root, entity, "🧬️schema/🔣️.json")));
  const validate = new Ajv({strict: false}).compile(schema);
  const motion = JSON.parse(await proposed(fixture));
  expect(validate(motion)).toBe(true);
  expect(motion.apertures.map((entry: {kind: string}) => entry.kind)).toEqual(["window", "window"]);
  const door = {id: 5, kind: "door", newVerticesM: [], newAreaM2: 2, newHeightM: null, newSillHeightM: 0};
  expect(validate({...motion, apertures: [...motion.apertures, door]})).toBe(true);
  const missingKind = {...door};
  Reflect.deleteProperty(missingKind, "kind");
  expect(validate({...motion, apertures: [missingKind]})).toBe(false);
  expect(validate({...motion, apertures: [{...door, kind: "skylight"}]})).toBe(false);
});

test("compound protobuf encodes both typed identities, coordinates, zero and absence", async () => {
  const schema = parseProtobuf(await proposed(join(root, "🛰️.proto")), {keepCase: true});
  const type = schema.root.lookupType(`${schema.package}.ReplaceSurfaceWithApertures`);
  const value = {id: 3, new_vertices_m: [{x: 1, y: 1, z: 0.1}], apertures: [
    {kind: "COMPOUND_OPENING_WINDOW", id: 5, new_vertices_m: [{x: 2, y: 1, z: 1}]},
    {kind: "COMPOUND_OPENING_DOOR", id: 5, new_area_m2: 2, new_sill_height_m: 0},
  ]};
  const bytes = type.encode(type.fromObject(value)).finish();
  expect(type.toObject(type.decode(bytes), {enums: String})).toEqual(value);
});

test("compound GraphQL exposes a required family and nullable scalar edits", async () => {
  const document = parseGraphql(await proposed(join(root, "🔗️.graphql")));
  const graph = buildASTSchema({...document, definitions: document.definitions.filter(definition =>
    (definition.kind === "EnumTypeDefinition" || definition.kind === "ObjectTypeDefinition") &&
    ["CompoundOpeningKind", "CompoundApertureVertices"].includes(definition.name.value))});
  const family = graph.getType("CompoundOpeningKind");
  const aperture = graph.getType("CompoundApertureVertices");
  expect(isEnumType(family) && family.getValues().map(value => value.name)).toEqual(["window", "door"]);
  if (!isObjectType(aperture)) throw Error("Missing compound aperture type");
  const fields = aperture.getFields();
  expect(fields.kind?.type.toString()).toBe("CompoundOpeningKind!");
  expect(["newAreaM2", "newHeightM", "newSillHeightM"].map(name => fields[name]?.type.toString())).toEqual(["Float", "Float", "Float"]);
});
