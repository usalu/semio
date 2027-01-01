import {expect, test} from "bun:test";
import {buildSchema, graphqlSync, isObjectType} from "graphql";
import {parse as parseProtobuf} from "protobufjs";
import {join} from "node:path";
import {ANY} from "./acceptance/model.ts";

const directory = join(ANY, "🧬️schema/🔺️diff/🧊️reference");
const json = await Bun.file(join(directory, "🔣️.json")).json();
const fixture = await Bun.file(new URL("./reference-wire-law.json", import.meta.url)).json();
const proto = parseProtobuf(await Bun.file(join(directory, "🛰️.proto")).text(), {keepCase: true});
const protoType = (name: string) => proto.root.lookupType(`${proto.package}.Energy${name}`);
const diff = protoType("ModelDiff");
const graph = buildSchema("scalar JSON\ntype Query { diff: EnergyModelDiff }\n" +
  await Bun.file(join(directory, "🔗️.graphql")).text());
const graphFields = (name: string) => {
  const type = graph.getType(`Energy${name}`);
  if (!isObjectType(type)) throw new Error(`Missing reference type ${name}`);
  return Object.keys(type.getFields()).sort();
};

function roundtrip(value: Record<string, unknown>) {
  const bytes = diff.encode(diff.fromObject(value)).finish();
  return diff.toObject(diff.decode(bytes), {bytes: Array});
}

function execute(query: string, value: Record<string, unknown>) {
  const result = graphqlSync({schema: graph, source: query, rootValue: {diff: value}});
  expect(result.errors).toBeUndefined();
  return result.data?.diff as any;
}

test("reference formats expose all native diff and door fields", () => {
  const headers = {referenced_model: "referencedModel", weather_link: "weatherLink", portable_weather: "portableWeather"};
  expect(Object.keys(diff.fields).map(name => headers[name as keyof typeof headers] ?? name).sort())
    .toEqual(Object.keys(json.properties).sort());
  expect(graphFields("ModelDiff")).toEqual(Object.keys(json.properties).sort());
  for (const name of ["ModelPatch", "DoorPatch", "DoorRows"]) {
    const expected = Object.keys(json.$defs[name].properties).sort();
    expect(Object.keys(protoType(name).fields).sort()).toEqual(expected);
    expect(graphFields(name)).toEqual(expected);
  }
  expect(protoType("SurfacePatch").fields.vertices_m.id).toBe(5);
  expect(protoType("FenestrationPatch").fields.vertices_m.id).toBe(17);
  expect(protoType("ShadingSurfacePatch").fields.vertices_m.id).toBe(3);
});

test("geometry diffs preserve unchanged, empty, and ordered authored rings", () => {
  for (const family of fixture.geometryFamilies) {
    for (const state of fixture.replacementStates) {
      const expected = state === "authored" ? fixture.ring : [];
      const vertices = expected.map(([x, y, z]: number[]) => ({x, y, z}));
      const protobufPatch = state === "unchanged"
        ? {id: fixture.doorId}
        : {id: fixture.doorId, vertices_m: {vertices}};
      const wire = roundtrip({model: {[family]: {modified: [protobufPatch]}}});
      const decoded = wire.model[family].modified[0];
      expect(decoded.id).toBe(fixture.doorId);
      expect(Object.hasOwn(decoded, "vertices_m")).toBe(state !== "unchanged");
      expect((decoded.vertices_m?.vertices ?? []).map(({x = 0, y = 0, z = 0}) => [x, y, z]))
        .toEqual(expected);
      const graphPatch = state === "unchanged" ? {id: fixture.doorId} : {id: fixture.doorId, vertices_m: expected};
      const response = execute(`{ diff { model { ${family} { modified { id vertices_m } } } } }`,
        {model: {[family]: {modified: [graphPatch]}}});
      expect(response.model[family].modified[0]).toEqual({
        id: fixture.doorId, vertices_m: state === "unchanged" ? null : expected,
      });
    }
  }
});

test("door edits retain authored scalar fields and an explicit zero sill", () => {
  const door = fixture.doorFields;
  const decoded = roundtrip({model: {doors: {modified: [door]}}});
  expect(decoded.model.doors.modified).toEqual([door]);
  expect(roundtrip({model: {doors: {modified: [{id: door.id}]}}}).model.doors.modified)
    .toEqual([{id: door.id}]);
  const query = "{ diff { model { doors { modified { id name surface_id construction_id area_m2 height_m sill_height_m } } } } }";
  expect(execute(query, {model: {doors: {modified: [door]}}}).model.doors.modified).toEqual([door]);
});

test("portable weather retains attach and detach and air design retains an empty replacement", () => {
  const encodeJson = (value: unknown) => Array.from(new TextEncoder().encode(JSON.stringify(value)));
  expect(roundtrip({model: {}})).toEqual({model: {}});
  const capture = encodeJson(fixture.weatherCapture);
  const design = encodeJson(fixture.airDesign);
  expect(roundtrip({
    portable_weather: {kind: "attached", capture},
    model: {air_system_designs: {rows: [design]}},
  })).toEqual({
    portable_weather: {kind: "attached", capture},
    model: {air_system_designs: {rows: [design]}},
  });
  expect(roundtrip({
    portable_weather: {kind: "detached"},
    model: {air_system_designs: {rows: []}},
  })).toEqual({portable_weather: {kind: "detached"}, model: {air_system_designs: {}}});

  const query = "{ diff { portableWeather { kind capture } model { air_system_designs } } }";
  expect(execute(query, {model: {}})).toEqual({portableWeather: null, model: {air_system_designs: null}});
  expect(execute(query, {
    portableWeather: {kind: "attached", capture: fixture.weatherCapture},
    model: {air_system_designs: [fixture.airDesign]},
  })).toEqual({
    portableWeather: {kind: "attached", capture: fixture.weatherCapture},
    model: {air_system_designs: [fixture.airDesign]},
  });
  expect(execute(query, {
    portableWeather: {kind: "detached"},
    model: {air_system_designs: []},
  })).toEqual({portableWeather: {kind: "detached", capture: null}, model: {air_system_designs: []}});
});
