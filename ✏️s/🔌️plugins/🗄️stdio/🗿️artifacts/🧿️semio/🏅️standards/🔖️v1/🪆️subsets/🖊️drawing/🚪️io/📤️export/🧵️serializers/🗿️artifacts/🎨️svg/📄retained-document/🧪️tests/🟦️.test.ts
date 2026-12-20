import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { SaxesParser } from "saxes";
import fixture from "../🧪️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.schema.json";

test("retained SVG fixture preserves viewport, layer and path", () => {
  expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
  const rows: Array<{ name: string; attrs: Record<string, unknown> }> = [];
  const parser = new SaxesParser();
  parser.on("opentag", tag => rows.push({ name: tag.name, attrs: tag.attributes }));
  parser.write(fixture.expected).close();
  expect(rows.map(row => row.name)).toEqual(["svg", "g", "path"]);
  expect(rows[0].attrs.viewBox).toBe(`0 0 ${fixture.canvas.width} ${fixture.canvas.height}`);
  expect(rows[0].attrs.width).toBe(String(fixture.canvas.width));
  expect(rows[0].attrs.height).toBe(String(fixture.canvas.height));
  expect(rows[1].attrs.id).toBe(`layer-${fixture.layerId}`);
  expect(rows[1].attrs.transform).toBe(`matrix(1,0,0,1,${fixture.groupTranslation.x},${fixture.groupTranslation.y})`);
  expect(rows[2].attrs.d).toBe("M 0 0 L 30 0 L 30 20 Z");
  expect(rows[2].attrs.fill).toBe("none");
  expect(rows[2].attrs.stroke).toBe("rgba(0,0,0,1)");
  expect(rows[2].attrs["stroke-width"]).toBe(String(fixture.stroke.width));
  const openRows: Array<{ name: string; attrs: Record<string, unknown> }> = [];
  const openParser = new SaxesParser();
  openParser.on("opentag", tag => openRows.push({ name: tag.name, attrs: tag.attributes }));
  openParser.write(fixture.expectedOpen).close();
  expect(openRows.map(row => row.name)).toEqual(["svg", "g", "path"]);
  expect(openRows[2].attrs.d).toBe("M 0 0 L 30 0 L 30 20");
});
