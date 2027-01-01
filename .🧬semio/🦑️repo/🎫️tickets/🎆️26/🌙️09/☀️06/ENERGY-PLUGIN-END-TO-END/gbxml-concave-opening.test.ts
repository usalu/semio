import { expect, test } from "bun:test";
import Ajv from "ajv";
import { SaxesParser } from "saxes";
import { ShapeUtils, Vector2 } from "three";
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/concave-opening.schema.json";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/concave-opening.json";

test("the gbXML aperture fixture retains a concave outline contained in the original host", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const original = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/imperial-two-rooms.xml").text();
  const xmlPoints = fixture.pointsFeet.map((point) => `<CartesianPoint>${point.map(value => `<Coordinate>${value}</Coordinate>`).join("")}</CartesianPoint>`).join("");
  const opening = new RegExp(`(<Opening id="${fixture.opening}"[^>]*>.*?<PolyLoop>).*?(</PolyLoop>)`, "su");
  const xml = original.replace(opening, (_, open, close) => open + xmlPoints + close);
  const stack: { name: string; id: string | undefined }[] = [];
  const rings = new Map<string, number[][]>();
  let coordinate = "";
  let point: number[] = [];
  const parser = new SaxesParser();
  parser.on("opentag", (tag) => {
    stack.push({ name: tag.name, id: tag.attributes.id });
    if (tag.name === "Coordinate") coordinate = "";
    if (tag.name === "CartesianPoint") point = [];
  });
  parser.on("text", (value) => { if (stack.at(-1)?.name === "Coordinate") coordinate += value; });
  parser.on("closetag", (tag) => {
    if (tag.name === "Coordinate") point.push(Number(coordinate));
    if (tag.name === "CartesianPoint") {
      const row = stack.findLast((node) => node.name === "Opening" || node.name === "Surface");
      if (row?.id) {
        const ring = rings.get(row.id) ?? [];
        ring.push(point);
        rings.set(row.id, ring);
      }
    }
    stack.pop();
  });
  parser.write(xml).close();
  const parsed = rings.get(fixture.opening)!;
  const host = rings.get(fixture.host)!;
  expect(parsed).toEqual(fixture.pointsFeet);
  expect(parsed.every(([x, y, z]) => y === host[0]![1] && host.some(vertex => vertex[0]! <= x!) && host.some(vertex => vertex[0]! >= x!) && host.some(vertex => vertex[2]! <= z!) && host.some(vertex => vertex[2]! >= z!))).toBe(true);
  const polygon = parsed.map(([x, , z]) => new Vector2(x! * fixture.feetToMeters, z! * fixture.feetToMeters));
  const triangles = ShapeUtils.triangulateShape(polygon, []);
  const area = triangles.reduce((sum, [a, b, c]) => sum + Math.abs(polygon[b!]!.clone().sub(polygon[a!]!).cross(polygon[c!]!.clone().sub(polygon[a!]!))) / 2, 0);
  expect(triangles).toHaveLength(6);
  expect(area).toBeCloseTo(fixture.areaM2, 12);
});
