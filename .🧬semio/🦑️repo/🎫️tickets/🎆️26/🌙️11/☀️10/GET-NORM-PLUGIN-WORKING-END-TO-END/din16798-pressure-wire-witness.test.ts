import { expect, test } from "bun:test";
import Ajv from "ajv";
import protobuf from "protobufjs";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const base = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
const read = async (path: string) => JSON.parse(await readFile(resolve(base, path), "utf8"));
const mutationSchema = await read("🧬️mutations/🔣️.json");
const snapshotSchema = await read("📸️snapshot/🔣️.json");
const diffSchema = await read("🔺️diff/🔣️.json");
const { parseDin16798Mutation } = await import(resolve(base, "🧬️mutations/🟦️.ts"));
const { parseDin16798Diff } = await import(resolve(base, "🔺️diff/🟦️.ts"));
const wind = { referenceWindSpeedMps: 4, siteRoughnessFactor: 0.8, siteTopographyFactor: 1, meteorologicalRoughnessFactor: 1, meteorologicalTopographyFactor: 1, weatherReference: "weather", exposureReference: "site" };
const envelope = { permeabilityM3HM2: 2.5, referenceAreaM2: 300, referencePressurePa: 50, pressureExponent: 0.65, testReference: "test" };
const steady = { zoneId: "zone", referenceTemperatureK: 293.15, referenceDensityKgM3: 1.2, outsideTemperatureK: 278.15, insideTemperatureK: 293.15, supplyKgH: 200, extractKgH: 180, paths: [{ id: "wall", kind: "envelopeLeakage", heightM: 2, windPressureCoefficient: 0.5, flowCoefficientM3HPaN: 5, pressureExponent: 0.65, reference: "test" }], conditionReference: "condition", siteWindWeatherReference: "weather" };

test("pressure mutation JSON agrees with independent Ajv and canonical reader", async () => {
  const ajv = new Ajv({ strict: false });
  ajv.addSchema(snapshotSchema);
  const branches = mutationSchema.oneOf.filter((entry: any) => ["ChangeEnvelopePressureTest", "ChangeSiteWind", "ChangeSteadyPressure"].some(name => name in entry.properties));
  expect(branches).toHaveLength(3);
  for (const dir of ["📐️change-envelope-pressure-test", "💨️change-site-wind", "🌀️change-steady-pressure"]) ajv.addSchema(await read(`🧬️mutations/${dir}/🧬️schema/🔣️.json`));
  expect(branches.every((branch: any) => Object.values<any>(branch.properties)[0].$ref)).toBe(true);
  const validate = ajv.compile({ ...mutationSchema, oneOf: branches });
  for (const [name, evidence] of [["ChangeSiteWind", wind], ["ChangeEnvelopePressureTest", envelope], ["ChangeSteadyPressure", steady]] as const) for (const value of [null, evidence]) {
    const mutation = { [name]: { value } };
    expect(validate(mutation)).toBe(true);
    expect(parseDin16798Mutation(mutation)).toEqual(mutation);
  }
  expect(validate({ ChangeSiteWind: {} })).toBe(false);
  expect(validate({ ChangeSiteWind: { value: wind, unexpected: true } })).toBe(false);
});

test("sparse pressure diff has matching JSON and protobuf field identities", async () => {
  const ajv = new Ajv({ strict: false });
  ajv.addSchema(snapshotSchema);
  const validate = ajv.compile(diffSchema);
  const input = { siteWind: wind, envelopePressureTest: envelope, steadyPressure: steady, clearEnvelopePressureTest: true, clearSiteWind: false, clearSteadyPressure: true };
  expect(validate(input)).toBe(true);
  const parsed = parseDin16798Diff(input);
  expect(parsed.siteWind).toEqual(wind);
  expect(parsed.clearEnvelopePressureTest).toBe(true);
  expect(validate({ ...input, unexpected: true })).toBe(false);
  const proto = protobuf.parse(await readFile(resolve(base, "🔺️diff/🛰️.proto"), "utf8")).root;
  const type = proto.lookupType("semio.s.norm.din16798.diff.Din16798Diff");
  expect(type.fields.siteWind.id).toBe(13);
  expect(type.fields.envelopePressureTest.id).toBe(11);
  expect(type.fields.steadyPressure.id).toBe(15);
  expect(type.fields.clearEnvelopePressureTest.id).toBe(12);
  const decoded = type.toObject(type.decode(type.encode(type.fromObject(input)).finish()));
  expect(decoded.siteWind).toEqual(wind);
  expect(decoded.envelopePressureTest).toEqual(envelope);
  expect(decoded.steadyPressure.zoneId).toBe(steady.zoneId);
  expect(decoded.steadyPressure.paths[0].id).toBe("wall");
  expect(decoded.clearEnvelopePressureTest).toBe(true);
  expect(decoded.clearSiteWind).toBe(false);
  expect(decoded.clearSteadyPressure).toBe(true);
});
