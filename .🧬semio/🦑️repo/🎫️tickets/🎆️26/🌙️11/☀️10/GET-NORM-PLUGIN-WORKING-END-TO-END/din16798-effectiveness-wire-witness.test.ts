import { expect, test } from "bun:test";
import Ajv from "ajv";
import { parse as parseProtobuf } from "protobufjs";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const base = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
const json = async (path: string) => JSON.parse(await readFile(resolve(base, path), "utf8"));
const snapshot = await json("📸️snapshot/🔣️.json");
const diff = await json("🔺️diff/🔣️.json");
const mutation = await json("🧬️mutations/🔣️.json");
const { parseDin16798Mutation } = await import(resolve(base, "🧬️mutations/🟦️.ts"));
const { parseDin16798ZonePatch } = await import(resolve(base, "🔺️diff/🟦️.ts"));

test("effectiveness set and clear agree across owned JSON, reader and independent protobuf", async () => {
  const names = ["ChangeZoneVentilationEffectiveness", "ClearZoneVentilationEffectiveness", "ChangeZoneVentilationEffectivenessReference", "ClearZoneVentilationEffectivenessReference"];
  const branches = mutation.oneOf.filter((b: any) => names.some(name => name in b.properties));
  expect(branches).toHaveLength(4);
  const ajv = new Ajv({ strict: false }); ajv.addSchema(snapshot);
  for (const dir of ["🌡️change-zone-ventilation-effectiveness", "🌡️clear-zone-ventilation-effectiveness", "📎️change-zone-ventilation-effectiveness-reference", "📎️clear-zone-ventilation-effectiveness-reference"]) ajv.addSchema(await json(`🧬️mutations/${dir}/🧬️schema/🔣️.json`));
  const validate = ajv.compile({ ...mutation, oneOf: branches });
  for (const operation of [
    { ChangeZoneVentilationEffectiveness: { zoneId: "z", newVentilationEffectiveness: 0.8 } },
    { ClearZoneVentilationEffectiveness: { zoneId: "z" } },
    { ChangeZoneVentilationEffectivenessReference: { zoneId: "z", newVentilationEffectivenessReference: "project" } },
    { ClearZoneVentilationEffectivenessReference: { zoneId: "z" } },
  ]) { expect(validate(operation)).toBe(true); expect(parseDin16798Mutation(operation)).toEqual(operation); }
  expect(validate({ ClearZoneVentilationEffectiveness: { zoneId: "z", unknown: true } })).toBe(false);
  const validateDiff = new Ajv({ strict: false }).addSchema(snapshot).compile(diff);
  const patch = { ventilationEffectiveness: 0.8, clearVentilationEffectivenessReference: true };
  expect(validateDiff({ zones: { modified: [{ id: "z", patch }] } })).toBe(true);
  expect(parseDin16798ZonePatch(patch)).toMatchObject(patch);
  const proto = parseProtobuf(await readFile(resolve(base, "🔺️diff/🛰️.proto"), "utf8")).root.lookupType("semio.s.norm.din16798.diff.Din16798ZonePatch");
  expect(proto.fields.ventilationEffectiveness.id).toBe(27);
  expect(proto.fields.clearVentilationEffectivenessReference.id).toBe(30);
  expect(proto.toObject(proto.decode(proto.encode(proto.fromObject(patch)).finish()))).toEqual(patch);
});
