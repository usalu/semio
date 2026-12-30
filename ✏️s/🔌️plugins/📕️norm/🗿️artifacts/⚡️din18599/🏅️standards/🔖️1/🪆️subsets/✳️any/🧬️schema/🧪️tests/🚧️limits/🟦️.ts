/** 🚧️ One refusal per kind of schema limit: the hand-kept readers admit and refuse exactly what Ajv does; the Rust decoder reads the same vectors in `../⚖️compliance/🦀️.rs`.
 * @see ./🧫️fixtures/🔣️.json
 * @see https://json-schema.org/draft/2020-12/json-schema-validation */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { parseDin18599Outline } from "../../💡️inferences/🟦️.ts";
import { parseAirTreatmentEvidence, parseDin18599MonthlyClimate, parseDin18599Snapshot, parseEnvelopeElement, parseThermalZone } from "../../📸️snapshot/🟦️.ts";
import { parseDin18599Artifact } from "../../🟦️.ts";
import { parseDin18599Diff, parseDin18599ElementsPatch, parseDin18599ZonesPatch } from "../../🔺️diff/🟦️.ts";

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
type Case = { id: string; type: keyof typeof READERS; limit: string; at: (string | number)[]; value?: Json; absent?: true; admitted: boolean };
type Schema = { $id: string; $schema?: string; $defs: Record<string, unknown> };
const READERS = { AirTreatmentEvidence: parseAirTreatmentEvidence, EnvelopeElement: parseEnvelopeElement, MonthlyClimate: parseDin18599MonthlyClimate, ThermalZone: parseThermalZone, Din18599Snapshot: parseDin18599Snapshot, Din18599Outline: parseDin18599Outline };
const root = join(import.meta.dir, "../..");
const read = <T>(path: string): T => JSON.parse(readFileSync(path, "utf8")) as T;
const vectors = read<{ schemas: Record<string, string>; valid: Record<string, Json>; cases: Case[] }>(join(import.meta.dir, "🧫️fixtures/🔣️.json"));
const oracle = (type: string): ((value: Json) => boolean) => {
  const { $defs, ...document } = read<Schema>(join(root, vectors.schemas[type]!, "🔣️.json"));
  const validate = new Ajv({ strict: false, logger: false }).compile($defs[type] === undefined ? { type: "object", properties: (document as unknown as { properties: object }).properties, $defs } : { $defs, $ref: `#/$defs/${type}` });
  return (value) => validate(value) as boolean;
};
const reads = (reader: (value: unknown) => unknown, value: Json): boolean => { try { reader(value); return true; } catch { return false; } };
const placed = ({ type, at, value, absent }: Case): Json => {
  const copy = structuredClone(vectors.valid[type]!);
  const owner = at.slice(0, -1).reduce<any>((node, key) => node[key], copy);
  expect(Object.hasOwn(owner, at.at(-1)!)).toBe(true);
  if (absent) delete owner[at.at(-1)!];
  else owner[at.at(-1)!] = value;
  return copy;
};

describe("schema limits", () => {
  for (const type of Object.keys(READERS) as Case["type"][]) {
    const judge = oracle(type);
    test(`${type} admits its valid record`, () => {
      expect([judge(vectors.valid[type]!), reads(READERS[type], vectors.valid[type]!)]).toEqual([true, true]);
    });
    for (const row of vectors.cases.filter((entry) => entry.type === type)) {
      test(`${type} ${row.admitted ? "admits" : "refuses"} ${row.id} (${row.limit})`, () => {
        const value = placed(row);
        expect([judge(value), reads(READERS[type], value)]).toEqual([row.admitted, row.admitted]);
      });
    }
  }

  test("both schemas bound the same number fields, and the mutations no wider", () => {
    const bounds = (node: any): Json => Object.fromEntries(["minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum"].filter((key) => node[key] !== undefined).map((key) => [key, node[key]]));
    const bounded = (schema: any): Record<string, Json> => Object.fromEntries([["", schema] as const, ...Object.entries<any>(schema.$defs)].flatMap(([type, node]) => Object.entries<any>(node.properties ?? {}).filter(([, field]) => Object.keys(bounds(field) as object).length > 0).map(([field, value]) => [`${type}.${field}`, bounds(value)])));
    const snapshot = bounded(read<any>(join(root, "📸️snapshot/🔣️.json")));
    expect(Object.keys(snapshot).filter((key) => /^(\.|ThermalZone|EnvelopeElement)/u.test(key)).length).toBe(19);
    const artifact = bounded(read<any>(join(root, "🔣️.json")));
    for (const [key, value] of Object.entries(artifact)) expect([key, value]).toEqual([key, snapshot[key]!]);
    expect(Object.keys(artifact).length).toBeGreaterThanOrEqual(19);
    const mutations = join(root, "🧬️mutations");
    const payloads = readdirSync(mutations).filter((name) => name.includes("change-") && existsSync(join(mutations, name, "🧬️schema/🔣️.json"))).flatMap((name) => {
      const type = name.includes("change-element-") ? "EnvelopeElement" : name.includes("change-zone-") ? "ThermalZone" : "";
      return Object.entries<any>(read<any>(join(mutations, name, "🧬️schema/🔣️.json")).properties).filter(([key]) => /^new[A-Z]/u.test(key)).map(([key, node]) => ({ key: `${type}.${key[3]!.toLowerCase()}${key.slice(4)}`, stated: bounds(node) as Record<string, number> }));
    }).filter(({ key }) => snapshot[key] !== undefined);
    expect(payloads.length).toBe(19);
    for (const { key, stated } of payloads) {
      const { minimum, exclusiveMinimum, maximum } = snapshot[key] as Record<string, number>;
      expect([key, (stated.exclusiveMinimum ?? stated.minimum)! >= (exclusiveMinimum ?? minimum)! && (exclusiveMinimum === undefined || stated.exclusiveMinimum !== undefined) && (maximum === undefined || stated.maximum! <= maximum)]).toEqual([key, true]);
    }
  });

  test("the change reader keeps the number bounds of the snapshot schema", () => {
    const { $defs, properties } = read<any>(join(root, "📸️snapshot/🔣️.json"));
    const patches = read<any>(join(root, "🔺️diff/🔣️.json")).$defs;
    const rows = (patch: string): Json => Object.fromEntries(Object.keys(patches[patch].properties).map((key) => [key, null]));
    let covered = 0;
    for (const [fields, base, parse] of [[properties, {}, parseDin18599Diff], [$defs.ThermalZone.properties, rows("Din18599ZonesPatch"), parseDin18599ZonesPatch], [$defs.EnvelopeElement.properties, rows("Din18599ElementsPatch"), parseDin18599ElementsPatch]] as const) {
      for (const [field, { minimum, exclusiveMinimum, maximum }] of Object.entries<any>(fields)) {
        if ((minimum ?? exclusiveMinimum) === undefined) continue;
        const wrap = (value: number): Json => ({ ...(base as Record<string, Json>), [field]: field === "transparentAreaRatio" ? { value } : value });
        expect(() => parse(wrap(minimum ?? exclusiveMinimum + 1))).not.toThrow();
        expect(() => parse(wrap(exclusiveMinimum ?? minimum - 1))).toThrow();
        if (maximum !== undefined) expect(() => parse(wrap(maximum))).not.toThrow();
        if (maximum !== undefined) expect(() => parse(wrap(maximum + 1))).toThrow();
        covered += 1;
      }
    }
    expect(covered).toBe(19);
  });

  test("the artifact schema lists the same choices as the snapshot schema", () => {
    const artifact = read<Schema>(join(root, "🔣️.json")).$defs as Record<string, { enum?: string[] }>;
    const snapshot = read<Schema>(join(root, "📸️snapshot/🔣️.json")).$defs as Record<string, { enum?: string[] }>;
    const listed = Object.entries(artifact).filter(([, node]) => node.enum !== undefined);
    expect(listed.length).toBeGreaterThanOrEqual(9);
    for (const [name, node] of listed) expect([name, node.enum]).toEqual([name, snapshot[name]!.enum]);
  });

  test("the artifact reader refuses an unknown building category", () => {
    const document = read<Record<string, Json>>(join(root, "../🎬️scene/🧪️tests/🧫️fixtures/📄️documents/📍️default/🔣️.json"));
    expect(reads(parseDin18599Artifact, document)).toBe(true);
    expect(reads(parseDin18599Artifact, { ...document, buildingCategory: "Castle" })).toBe(false);
  });
});
