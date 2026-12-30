import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Box2, Vector2 } from "three";
import fixture from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/📦️shelf-reservation/🔣️.json" with { type: "json" };
import schema from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/📦️shelf-reservation/🧬️.json" with { type: "json" };
import retained from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-text-renderer/🔣️retained-admission.json" with { type: "json" };
import retainedSchema from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-text-renderer/🧬️retained-admission.json" with { type: "json" };

test("atlas shelf fixture fits inside an independent geometry box", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const [pageWidth, pageHeight] = row.page;
    const [cursorX, cursorY, rowHeight] = row.cursor;
    const [width, height] = row.glyph;
    const wrapped = cursorX! + width! + 2 >= pageWidth!;
    const x = wrapped ? 1 : cursorX!;
    const y = wrapped ? cursorY! + rowHeight! + 2 : cursorY!;
    const noOverflow = cursorX! + width! + 2 <= 0xffffffff && y <= 0xffffffff;
    const page = new Box2(new Vector2(0, 0), new Vector2(pageWidth, pageHeight));
    const glyph = new Box2(new Vector2(x, y), new Vector2(x + width!, y + height!));
    expect(noOverflow && page.containsBox(glyph)).toBe(row.accepted);
    if (row.accepted) {
      expect([x, y]).toEqual(row.origin);
      expect([x + width! + 2, y, Math.max(wrapped ? 0 : rowHeight!, height!)]).toEqual(row.next);
    }
  }
});

test("the retained fixture fits one glyph and refuses the next shelf", () => {
  expect(new Ajv().validate(retainedSchema, retained)).toBe(true);
  const [width, height] = retained.page;
  const [glyphWidth, glyphHeight] = retained.glyph;
  const page = new Box2(new Vector2(0, 0), new Vector2(width, height));
  expect(page.containsBox(new Box2(new Vector2(1, 1), new Vector2(1 + glyphWidth!, 1 + glyphHeight!)))).toBe(true);
  const nextY = 1 + glyphHeight! + 2;
  expect(page.containsBox(new Box2(new Vector2(1, nextY), new Vector2(1 + glyphWidth!, nextY + glyphHeight!)))).toBe(false);
});
