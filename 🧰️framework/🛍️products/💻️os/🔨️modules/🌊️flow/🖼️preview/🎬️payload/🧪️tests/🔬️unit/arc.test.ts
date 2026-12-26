/** 🏹️ The shared arc midpoints agree with Three.js SVGLoader. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import { JSDOM } from "jsdom";
import { SVGLoader } from "three/examples/jsm/loaders/SVGLoader.js";

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/arc.json", import.meta.url), "utf8"));

test("arc midpoint fixtures match SVG geometry", () => {
  const schema = JSON.parse(readFileSync(new URL("../🧫️fixtures/arc.schema.json", import.meta.url), "utf8"));
  expect(new Ajv2020({ strict: false }).compile(schema)(fixture)).toBe(true);
  const previous = globalThis.DOMParser;
  try {
    globalThis.DOMParser = new JSDOM("").window.DOMParser as unknown as typeof DOMParser;
    for (const row of fixture.rows) {
      const d = `M ${row.from.join(" ")} A ${row.rx} ${row.ry} ${row.rotation} ${Number(row.largeArc)} ${Number(row.sweep)} ${row.to.join(" ")}`;
      const point = new SVGLoader().parse(`<svg xmlns="http://www.w3.org/2000/svg"><path d="${d}"/></svg>`).paths[0]!.subPaths[0]!.getPoint(0.5);
      expect(point.x).toBeCloseTo(row.mid[0], 5);
      expect(point.y).toBeCloseTo(row.mid[1], 5);
    }
  } finally { globalThis.DOMParser = previous; }
});
