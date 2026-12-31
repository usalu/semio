/** 🧱 Checks physical geometry and authored quantities using an independent IFC reader. */
import {expect, test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import specification from "./IFC4-RAIL-DEPTH-CASE.json";

const source = await Bun.file(specification.fixture).text();
const webIfc = createRequire(import.meta.url)(resolve(import.meta.dirname, "🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
type Point = [number, number, number];

function expectedSource(after: readonly string[]): string {
  let edited = source;
  for (const [index,change] of specification.changes.entries()) {
    const record = new RegExp("^#" + change.id + "=" + change.type + "\\([^\\n]*\\);$", "gm");
    const matches = [...edited.matchAll(record)];
    expect(matches).toHaveLength(1);
    const original = matches[0][0];
    const args = original.slice(original.indexOf("(") + 1, -2).split(",");
    expect(args[change.argumentIndex]).toBe(change.before);
    args[change.argumentIndex] = after[index];
    edited = edited.replace(original, original.slice(0, original.indexOf("(") + 1) + args.join(",") + ");");
  }
  return edited;
}

function relative(point: Point, origin: Point): Point {
  return [point[0] - origin[0], point[1] - origin[1], point[2] - origin[2]];
}

function determinant(a: Point, b: Point, c: Point): number {
  return a[0] * (b[1] * c[2] - b[2] * c[1]) -
    a[1] * (b[0] * c[2] - b[2] * c[0]) +
    a[2] * (b[0] * c[1] - b[1] * c[0]);
}

function measureWall(api: InstanceType<typeof webIfc.IfcAPI>, model: number) {
  const mesh = api.GetFlatMesh(model, specification.wall.id);
  expect(mesh.geometries.size()).toBe(1);
  const part = mesh.geometries.get(0);
  const geometry = api.GetGeometry(model, part.geometryExpressID);
  try {
    const coordinates = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const indices = api.GetIndexArray(geometry.GetIndexData(), geometry.GetIndexDataSize());
    const transform = part.flatTransformation;
    const points: Point[] = [];
    for (let i = 0; i < coordinates.length; i += 6) {
      const [x, y, z] = coordinates.subarray(i, i + 3);
      points.push([0, 1, 2].map(axis =>
        transform[12 + axis] + x * transform[axis] + y * transform[4 + axis] + z * transform[8 + axis],
      ) as Point);
    }
    const keys = points.map(point => point.map(axis => Math.round(axis * 1e6)).join(","));
    const edges = new Map<string, number>();
    const origin = points[0];
    let signedVolume = 0;
    for (let i = 0; i < indices.length; i += 3) {
      const [a, b, c] = indices.subarray(i, i + 3);
      signedVolume += determinant(relative(points[a], origin), relative(points[b], origin), relative(points[c], origin)) / 6;
      for (const [left, right] of [[a, b], [b, c], [c, a]]) {
        const edge = [keys[left], keys[right]].sort().join("|");
        edges.set(edge, (edges.get(edge) ?? 0) + 1);
      }
    }
    expect(new Set(keys).size).toBe(8);
    expect(indices.length / 3).toBe(12);
    expect(edges.size).toBe(18);
    expect([...edges.values()]).toEqual(Array(18).fill(2));
    return {
      spans: [0, 1, 2].map(axis => {
        const values = points.map(point => point[axis]);
        return Math.max(...values) - Math.min(...values);
      }).sort((a, b) => a - b),
      volume: Math.abs(signedVolume),
    };
  } finally {
    geometry.delete();
    mesh.geometries.delete();
  }
}

test("WebIFC independently checks the atomic IFC4 wall depth and quantity case", async () => {
  const api = new webIfc.IfcAPI();
  await api.Init();
  const alternate = process.env.IFC_RAIL_DEPTH_CASE ?? "standard";
  expect(["standard","shorthand","exponent"]).toContain(alternate);
  const target = alternate==="shorthand"||alternate==="exponent" ? specification.alternateDepths[alternate] : undefined;
  const after = target ? [target.depth,target.depth,target.side,target.side,target.volume,target.volume]
    : specification.changes.map(change => change.after);
  const expected = expectedSource(after);
  const actual = process.env.IFC_RAIL_DEPTH_EXPORT;
  const edited = actual ? await Bun.file(resolve(import.meta.dirname, "🗑️generated", actual)).text() : expected;
  expect(edited).toBe(expected);
  for (const [state, bytes] of [["before", source], ["after", edited]] as const) {
    const model = api.OpenModel(new TextEncoder().encode(bytes));
    try {
      const wall = api.GetLine(model, specification.wall.id);
      expect(wall.GlobalId.value).toBe(specification.wall.globalId);
      const measured = measureWall(api, model);
      expect(measured.spans[0]).toBeCloseTo(0.3, 5);
      expect(measured.spans[1]).toBeCloseTo(state === "before" ? 2.8 : Number(after[0]), 5);
      expect(measured.spans[2]).toBeCloseTo(8, 5);
      expect(measured.volume).toBeCloseTo(state === "before" ? 6.72 : Number(after[4]), 5);
      const relationship = api.GetLine(model, specification.quantityRelation);
      expect(relationship.RelatingPropertyDefinition.value).toBe(specification.quantitySet);
      expect(relationship.RelatedObjects.map((ref: {value: number}) => ref.value)).toEqual([specification.wall.id]);
      for (const [index,change] of specification.changes.entries()) {
        const entry = api.GetLine(model, change.id);
        const attribute = "name" in change ? change.type.slice("IFCQUANTITY".length).toLowerCase() : "";
        const field = attribute ? attribute[0].toUpperCase() + attribute.slice(1) + "Value" : change.attribute;
        if ("name" in change) expect(entry.Name.value).toBe(change.name);
        expect(entry[field].value).toBe(Number(state==="before"?change.before:after[index]));
      }
      for (const quantity of specification.unchangedQuantities) {
        const entry = api.GetLine(model, quantity.id);
        expect(entry.Name.value).toBe(quantity.name);
        expect((entry.LengthValue ?? entry.AreaValue).value).toBe(Number(quantity.value));
      }
    } finally {
      api.CloseModel(model);
    }
  }
});
