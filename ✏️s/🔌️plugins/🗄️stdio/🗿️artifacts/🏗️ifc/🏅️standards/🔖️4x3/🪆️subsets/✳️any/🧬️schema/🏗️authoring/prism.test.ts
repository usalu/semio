import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import cases from "./prism-cases.json";
import schema from "./prism.schema.json";
import wall from "./wall-cases.json";
import { createIfc4x3WallDiff, insertIfc4x3WallSteps } from "./wall.ts";
import { parseIfc4x3Step, writeIfc4x3Step, ifcNumber } from "../../🚪️io/step.ts";
import { drainIfcIoSteps } from "../../🚪️io/control.ts";
import { applyIfcDiff, inverseIfcDiff } from "../🔺️diff/🟦️.ts";
import { validateIfc4x3Express } from "../⚖️validation/population.ts";
import { extractIfc4x3Triangles } from "../../🚪️io/geometry.ts";
import { ifcAttributeDeclarations } from "../📚️catalog/🟦️.ts";
import type { IfcEntity } from "../📸️snapshot/🟦️.ts";

const field = (entity: IfcEntity, name: string) => entity.args[ifcAttributeDeclarations(entity.name)!.findIndex(a => a.name === name)]!;
test("prism vectors and closed command kind satisfy neutral schemas", () => {
  expect(new Ajv().compile(schema)(cases)).toBe(true);
  const command = new Ajv().compile(require("./wall.schema.json"));
  expect(command({ ...wall, kind: "slab" })).toBe(true);
  expect(command({ ...wall, kind: "column" })).toBe(true);
  expect(command({ ...wall, kind: "beam" })).toBe(true);
  expect(command({ ...wall, kind: "ceiling" })).toBe(false);
});
test("slab, column and beam are valid positioned metre prisms with reversible transactions", async () => {
  const blank = await parseIfc4x3Step(await readFile(new URL("../../✏️editor/blank.ifc", import.meta.url), "utf8"));
  for (const c of cases) {
    const kind = c.kind as "slab" | "column" | "beam", input = { ...wall, firstId: BigInt(wall.firstId), kind, name: c.name, length: c.length, thickness: c.thickness, height: c.height, position: { x: c.x, y: c.y } };
    const diff = createIfc4x3WallDiff(blank, input), snapshot = applyIfcDiff(blank, diff);
    expect(applyIfcDiff(snapshot, inverseIfcDiff(blank, diff))).toEqual(blank);
    expect((await validateIfc4x3Express(snapshot)).valid).toBe(true);
    const product = snapshot.entities.find(e => e.name === c.entity)!;
    expect(field(product, "Name")).toEqual({ kind: "string", value: c.name });
    expect(field(product, "PredefinedType")).toEqual({ kind: "enum", value: "NOTDEFINED" });
    const resolve = (entity: IfcEntity, name: string) => { const value = field(entity, name); if (value.kind !== "reference") throw Error("reference expected"); return snapshot.entities.find(e => e.id === value.value)!; };
    const local = resolve(product, "ObjectPlacement"), axis = resolve(local, "RelativePlacement"), point = resolve(axis, "Location"), coordinates = field(point, "Coordinates");
    if (coordinates.kind !== "aggregate") throw Error("coordinates expected");
    if (kind === "beam") {
      expect(coordinates.value.map(ifcNumber)).toEqual([c.x - c.length / 2, c.y, c.height / 2]);
      const direction = field(resolve(axis, "Axis"), "DirectionRatios");
      if (direction.kind !== "aggregate") throw Error("beam axis ratios expected");
      expect(direction.value.map(ifcNumber)).toEqual([1, 0, 0]);
    } else {
      expect(coordinates.value.map(ifcNumber)).toEqual([c.x, c.y, 0]);
    }
    const profile = snapshot.entities.find(e => e.name === "IFCRECTANGLEPROFILEDEF")!, solid = snapshot.entities.find(e => e.name === "IFCEXTRUDEDAREASOLID")!;
    expect([ifcNumber(field(profile, "XDim")), ifcNumber(field(profile, "YDim")), ifcNumber(field(solid, "Depth"))])
      .toEqual(kind === "beam" ? [c.thickness, c.height, c.length] : [c.length, c.thickness, c.height]);
    expect((await extractIfc4x3Triangles(snapshot)).artifact).toHaveLength(1);
    expect(await parseIfc4x3Step(await writeIfc4x3Step(snapshot))).toEqual(snapshot);
    const insertion = drainIfcIoSteps(insertIfc4x3WallSteps(snapshot, { kind, name: c.name, length: c.length, thickness: c.thickness, height: c.height, position: { x: c.x, y: c.y }, guid: "0JJJJJJJJJJJJJJJJJJJJJ" }));
    const next = applyIfcDiff(snapshot, insertion);
    expect(next.entities.filter(e => e.name === c.entity)).toHaveLength(2);
    expect(applyIfcDiff(next, inverseIfcDiff(snapshot, insertion))).toEqual(snapshot);
  }
  expect(() => createIfc4x3WallDiff(blank, { ...wall, firstId: BigInt(wall.firstId), kind: "ceiling" as never })).toThrow("wall.kind");
  expect(() => drainIfcIoSteps(insertIfc4x3WallSteps(applyIfcDiff(blank, createIfc4x3WallDiff(blank, { ...wall, firstId: BigInt(wall.firstId) })), { kind: "ceiling" as never, name: "Invalid", length: 1, thickness: 1, height: 1, position: { x: 0, y: 0 }, guid: "0JJJJJJJJJJJJJJJJJJJJJ" }))).toThrow("wall.kind");
});
