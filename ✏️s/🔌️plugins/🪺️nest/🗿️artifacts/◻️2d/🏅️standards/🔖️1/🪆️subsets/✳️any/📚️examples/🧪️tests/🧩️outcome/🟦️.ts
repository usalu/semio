// 🧪️ Every bundled example is a valid nest2d problem. The repository geometry is checked against the
// third-party `polygon-clipping` and `d3-polygon` libraries.

import { describe, expect, it } from "bun:test";
import { polygonArea } from "d3-polygon";

import expected from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { document as curvedRails } from "../../🛤️curved-rails/🟦️.ts";
import { document as cabinetPanels } from "../../🗄️cabinet-panels/🟦️.ts";
import { document as leatherHide } from "../../🐄️leather-hide/🟦️.ts";
import { document as sweatshirtMarker } from "../../👕️sweatshirt-marker/🟦️.ts";
import { area, bounds, checkContour, clip, contourRing, orientations, regionArea, rotate, stockRing, usableRegion, type Problem, type Ring } from "../🧰️support/🟦️.ts";

const documents: Record<string, Problem> = {
  "cabinet-panels": cabinetPanels() as unknown as Problem,
  "sweatshirt-marker": sweatshirtMarker() as unknown as Problem,
  "leather-hide": leatherHide() as unknown as Problem,
  "curved-rails": curvedRails() as unknown as Problem,
};

const ascending = (ids: readonly string[]) => ids.every((id, index) => index === 0 || ids[index - 1]! < id);
const demand = (parts: Problem["parts"]) =>
  parts.reduce((sum, part) => sum + part.quantity * (area(contourRing(part.outline)) - part.holes.reduce((holes, hole) => holes + area(contourRing(hole)), 0)), 0);
const compatible = (part: Problem["parts"][number], stock: Problem["stock"][number]) =>
  part.material === stock.material && part.thickness === stock.thickness && (part.allowedStockIds.length === 0 || part.allowedStockIds.includes(stock.id));

describe("bundled nest2d examples", () => {
  it("is exactly the expected roster", () => {
    expect(Object.keys(documents)).toEqual(expected.examples.map((example) => example.id));
    for (const example of expected.examples) {
      const problem = documents[example.id]!;
      expect(problem.parts.map((part) => part.id)).toEqual(example.partIds);
      expect(problem.stock.map((stock) => stock.id)).toEqual(example.stockIds);
      expect(problem.parts.reduce((sum, part) => sum + part.quantity, 0)).toBe(example.instanceCount);
      expect(example.label.en.length).toBeGreaterThan(0);
      expect(example.label.de.length).toBeGreaterThan(0);
    }
  });

  for (const [id, problem] of Object.entries(documents)) {
    describe(id, () => {
      it("keeps ids unique, ascending and known", () => {
        expect(ascending(problem.parts.map((part) => part.id))).toBe(true);
        expect(ascending(problem.stock.map((stock) => stock.id))).toBe(true);
        for (const stock of problem.stock) expect(ascending(stock.zones.map((zone) => zone.id))).toBe(true);
        for (const part of problem.parts) for (const stockId of part.allowedStockIds) expect(problem.stock.map((stock) => stock.id)).toContain(stockId);
        for (const row of [...problem.parts, ...problem.stock]) expect(Number.isInteger(row.quantity) && row.quantity >= 1).toBe(true);
        expect(problem.placements).toEqual([]);
      });

      it("has only simple contours with holes and zones inside their outline", () => {
        for (const part of problem.parts) {
          const outline = checkContour(contourRing(part.outline));
          checkNested(outline, part.holes.map((hole) => checkContour(contourRing(hole))));
        }
        for (const stock of problem.stock) {
          const outline = checkContour(stockRing(stock.outline));
          checkNested(outline, stock.holes.map((hole) => checkContour(contourRing(hole))));
          for (const zone of stock.zones) {
            const ring = checkContour(contourRing(zone.outline));
            expect(regionArea(clip.difference([ring], [outline]))).toBeLessThan(1e-3);
          }
        }
      });

      it("lets every part fit a compatible stock of sufficient grade", () => {
        for (const part of problem.parts) {
          const ring = contourRing(part.outline);
          const fits = problem.stock.filter((stock) => compatible(part, stock)).some((stock) => {
            const [width, height] = bounds(stockRing(stock.outline));
            const usable = [width - stock.margin.left - stock.margin.right, height - stock.margin.top - stock.margin.bottom] as const;
            return orientations(part.orientation).some((degrees) => {
              const [w, h] = bounds(rotate(ring, degrees));
              return w <= usable[0] && h <= usable[1];
            });
          });
          expect(`${part.id}: ${fits}`).toBe(`${part.id}: true`);
        }
      });

      it("asks for a sane share of the stock area at every grade", () => {
        for (const material of new Set(problem.parts.map((part) => `${part.material}/${part.thickness}`))) {
          const parts = problem.parts.filter((part) => `${part.material}/${part.thickness}` === material);
          const stock = problem.stock.filter((sheet) => `${sheet.material}/${sheet.thickness}` === material);
          const supply = (grade: number) => stock.reduce((sum, sheet) => sum + sheet.quantity * regionArea(usableRegion(sheet, grade)), 0);
          const share = demand(parts) / supply(0);
          expect(share).toBeGreaterThan(0.15);
          expect(share).toBeLessThan(0.85);
          for (const grade of new Set(parts.flatMap((part) => part.minimumGrade ?? []))) {
            expect(demand(parts.filter((part) => (part.minimumGrade ?? 0) >= grade))).toBeLessThan(0.85 * supply(grade));
          }
        }
      });
    });
  }
});

/** 🕳️ Holes lie inside the outline and do not overlap one another. */
function checkNested(outline: Ring, holes: readonly Ring[]): void {
  holes.forEach((hole, index) => {
    expect(regionArea(clip.difference([outline], [hole]))).toBeCloseTo(Math.abs(polygonArea(outline)) - Math.abs(polygonArea(hole)), 3);
    for (const other of holes.slice(index + 1)) expect(regionArea(clip.intersection([hole], [other]))).toBe(0);
  });
}
