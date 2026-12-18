import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/react";
import { StatCell } from "../../🟦️.tsx";
import { SharedBorderRow } from "../../../🪢️SharedBorderRow/🟦️.tsx";

afterEach(cleanup);

describe("StatCell", () => {
  it("shows a label over a value as one cell of the row", () => {
    const { container } = render(<SharedBorderRow><StatCell label="Points" value="42" /><StatCell label="Rank" value="3" /></SharedBorderRow>);
    const cells = [...container.querySelectorAll("[data-slot=stat-cell]")];
    expect(cells.map(cell => cell.parentElement?.getAttribute("data-slot"))).toEqual(["shared-border-row", "shared-border-row"]);
    expect(cells.every(cell => cell.hasAttribute("data-shared-border-cell"))).toBe(true);
    expect(cells[0]!.querySelector("[data-slot=stat-cell-label]")?.textContent).toBe("Points");
    expect(cells[0]!.querySelector("[data-slot=stat-cell-value]")?.textContent).toBe("42");
  });
});
