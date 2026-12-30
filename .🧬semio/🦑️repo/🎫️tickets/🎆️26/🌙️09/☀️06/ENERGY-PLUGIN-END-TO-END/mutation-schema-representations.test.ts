import {expect, test} from "bun:test";
import {parse as parseGraphql} from "graphql";
import {parse as parseProtobuf} from "protobufjs";
import {join} from "node:path";
import {ANY} from "./acceptance/model.ts";

const root = join(ANY, "🧬️schema/🧬️mutations");
const source = await Bun.file(join(root, "🦀️.rs")).text();
const variants = [...source.split("pub enum EnergyModelMutation {")[1]!.split("\n}")[0]!.matchAll(/^    (\w+)\(/gmu)].map(row => row[1]).sort();
const proto = parseProtobuf(await Bun.file(join(root, "🛰️.proto")).text(), {keepCase: true});
const mutation = proto.root.lookupType(`${proto.package}.EnergyModelMutation`);

test("the complete Energy mutation set has unique protobuf fields and GraphQL types", async () => {
  expect(Object.values(mutation.fields).map(field => field.type).sort()).toEqual(variants);
  expect(new Set(Object.values(mutation.fields).map(field => field.id)).size).toBe(variants.length);
  expect(mutation.fields.change_site_latitude!.id).toBe(16);
  expect(mutation.fields.change_glazing_material_solar_reflectance_front!.id).toBe(924);
  const graph = parseGraphql(await Bun.file(join(root, "🔗️.graphql")).text());
  const union = graph.definitions.find(definition => definition.kind === "UnionTypeDefinition" && definition.name.value === "EnergyModelMutation");
  expect(union?.kind === "UnionTypeDefinition" && union.types?.map(member => member.name.value).sort()).toEqual(variants);
  const economizer = graph.definitions.find(definition => definition.kind === "UnionTypeDefinition" && definition.name.value === "AirEconomizerDesign");
  expect(economizer?.kind === "UnionTypeDefinition" && economizer.types?.map(member => member.name.value)).toEqual([
    "DifferentialAirEconomizerDesign", "FixedDryBulbAirEconomizerDesign",
  ]);
  const fixed = graph.definitions.find(definition => definition.kind === "ObjectTypeDefinition" && definition.name.value === "FixedDryBulbAirEconomizerDesign");
  expect(fixed?.kind === "ObjectTypeDefinition" && fixed.fields?.find(field => field.name.value === "lockoutC")?.type.kind).toBe("NonNullType");
});

test("protobuf preserves the authored central-air design, nullable removal and an explicit insertion rank", async () => {
  const fixture = await Bun.file(join(ANY, "🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json")).json();
  const native = fixture.model.air_system_designs[0];
  const design = {
    ...native,
    heating: {...native.heating, source: "NATURAL_GAS"},
    economizer: {differential: "DIFFERENTIAL_DRY_BULB"},
    terminals: native.terminals.map((terminal: {zone_id: number; supply_flow_m3_s: number; reheat: {source: string} | null}) => ({
      zone_id: terminal.zone_id,
      supply_flow_m3_s: terminal.supply_flow_m3_s,
      ...(terminal.reheat ? {reheat: {...terminal.reheat, source: "ELECTRICITY"}} : {}),
    })),
  };
  const type = proto.root.lookupType(`${proto.package}.ConfigureAirSystem`);
  for (const value of [
    {air_loop_id: native.air_loop_id, design, index: 0},
    {air_loop_id: native.air_loop_id, design: {...design, economizer: {fixed_dry_bulb_lockout_c: 13}}},
    {air_loop_id: native.air_loop_id},
  ]) {
    const bytes = type.encode(type.fromObject(value)).finish();
    expect(type.toObject(type.decode(bytes), {enums: String})).toEqual(value);
  }
});
