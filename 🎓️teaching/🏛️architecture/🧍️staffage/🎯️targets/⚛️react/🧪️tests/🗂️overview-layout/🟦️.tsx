/** 🗂️ The root grid keeps every cell and has no hole with ten categories: the last cell stretches over the free columns and the row weights follow the cell count.
 * @see ../../🔨️modules/🏠️overview/🟦️.tsx
 */
import { describe, expect, it } from "vitest";
import { ROOT_PAGES } from "../../🔨️modules/🏠️overview/🧭️index/🟦️.ts";
import { placementOf, rootRows, rowWeightsOf } from "../../🔨️modules/🏠️overview/🖥️desktop/🟦️.tsx";

describe.each([3, 2] as const)("root grid with %s columns", (columns) => {
  const cells = ROOT_PAGES.map((id) => ({ id, ...placementOf(id, columns) }));

  it("places every page once, inside the columns and rows", () => {
    const keys = new Set<string>();
    for (const cell of cells) {
      expect(cell.column).toBeGreaterThanOrEqual(1);
      expect(cell.column + cell.span - 1).toBeLessThanOrEqual(columns);
      expect(cell.row).toBeLessThanOrEqual(rootRows(columns));
      for (let c = cell.column; c < cell.column + cell.span; c++) expect(keys.has(`${cell.row}/${c}`)).toBe(false), keys.add(`${cell.row}/${c}`);
    }
    expect(keys.size).toBe(rootRows(columns) * columns);
  });

  it("keeps the playground card with the others of the last row", () => {
    const playground = cells.find((cell) => cell.id === "playground")!;
    expect(playground.row).toBe(rootRows(columns));
    expect(playground.column + playground.span - 1).toBe(columns);
  });
});

describe("row weights", () => {
  it.each(["desktop", "tablet"] as const)("have one weight per row on %s", (breakpoint) => {
    expect(rowWeightsOf(breakpoint)).toHaveLength(rootRows(breakpoint === "desktop" ? 3 : 2));
  });
});
