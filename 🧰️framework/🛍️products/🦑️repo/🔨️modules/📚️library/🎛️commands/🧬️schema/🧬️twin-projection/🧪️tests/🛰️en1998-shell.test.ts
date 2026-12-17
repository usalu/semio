/** 🛢️ Verifies EN 1998 shell protobuf projection and wire compatibility. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import protobuf from "protobufjs";
import { renderProtobuf } from "../🛰️protobuf/🟦️.ts";
import { definitionsOf } from "../🧩️model/🟦️.ts";

const base = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any";
const schemaDir = `${base}/🧬️schema`;
const fixtures = `${base}/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures`;
const json = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const fixture = json(`${fixtures}/🔣️.json`);
const roster = json(`${fixtures}/tank-shell.json`);
const tags = ["annex", "site", "buildings", "bridges", "assessments", "silos", "tanks", "foundations", "retainingWalls", "towers", "soilLayers", "diaphragms", "accelerograms", "piers", "bearings", "joints", "placements", "tieBeams", "slopes", "isolationSystems", "pierBases", "criticalRegions", "cases", "tankShellAssessments"];

test("EN 1998 artifact and snapshot preserve existing protobuf tags and round-trip shell evidence", () => {
  for (const dir of [schemaDir, `${schemaDir}/📸️snapshot`]) {
    const schema = json(`${dir}/🔣️.json`);
    const module = { dir, jsonPath: `${dir}/🔣️.json`, schema, id: schema.$id, twins: ["protobuf" as const], definitions: definitionsOf(schema) };
    const generated = renderProtobuf(module, new Map());
    const committed = readFileSync(`${dir}/🛰️.proto`, "utf8");
    expect(committed).toBe(generated);
    const root = protobuf.parse(committed).root.resolveAll();
    const type = root.lookupType(`${root.nestedArray[0]!.fullName.slice(1)}.${schema.title}`);
    for (const [index, field] of tags.entries()) expect(type.fields[field]!.id).toBe(index + 1);
    expect(root.lookupEnum(`${root.nestedArray[0]!.fullName.slice(1)}.DeGroundCombo`).values).toEqual({ DE_GROUND_COMBO_A_R: 0, DE_GROUND_COMBO_B_R: 1, DE_GROUND_COMBO_C_R: 2, DE_GROUND_COMBO_B_T: 3, DE_GROUND_COMBO_C_T: 4, DE_GROUND_COMBO_C_S: 5 });
    const cases = [{ id: "case-1", labelEn: "Example", labelDe: "Beispiel", entryId: "EN1998", numbers: [{ id: "scale", value: 1.234567890123 }], texts: [{ id: "axis", value: "x" }] }];
    const caseMessage = type.fromObject({ cases });
    expect(type.toObject(type.decode(type.encode(caseMessage).finish())).cases).toEqual(cases);
    const value = { annex: fixture.annex, tankShellAssessments: roster };
    const encoded = type.encode(type.fromObject(value)).finish();
    const decoded = type.toObject(type.decode(encoded), { defaults: true });
    expect(decoded.tankShellAssessments).toEqual(roster);
    expect(decoded.annex).toBe(fixture.annex);
    const old = type.encode(type.fromObject({ annex: fixture.annex })).finish();
    expect(type.encode(type.fromObject({ annex: fixture.annex, tankShellAssessments: [] })).finish()).toEqual(old);
    const reader = protobuf.Reader.create(encoded);
    expect(reader.uint32()).toBe(10);
    expect(reader.string()).toBe(fixture.annex);
    expect(reader.uint32()).toBe((24 << 3) | 2);
  }
});
