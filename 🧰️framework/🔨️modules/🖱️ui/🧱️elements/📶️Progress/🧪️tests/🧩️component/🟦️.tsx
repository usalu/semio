import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/react";
import { Progress } from "../../🟦️.tsx";
import { SharedBorderRow } from "../../../🪢️SharedBorderRow/🟦️.tsx";

afterEach(cleanup);

describe("Progress", () => {
  it("is a named native progress bar with its count, in one shared-border cell", () => {
    const { getByRole, container } = render(<SharedBorderRow><Progress label="Quiz" value={3} max={5} valueText="3 / 5" /></SharedBorderRow>);
    const bar = getByRole("progressbar", { name: "Quiz" }) as HTMLProgressElement;
    expect(bar.tagName).toBe("PROGRESS");
    expect(bar.value).toBe(3);
    expect(bar.max).toBe(5);
    expect(bar.getAttribute("aria-valuetext")).toBe("3 / 5");
    const cell = container.querySelector("[data-slot=progress]")!;
    expect(cell.hasAttribute("data-shared-border-cell")).toBe(true);
    expect(cell.querySelector("[data-slot=progress-value]")?.textContent).toBe("3 / 5");
  });

  it("is indeterminate without a value and shows no count without valueText", () => {
    const { getByRole, container } = render(<Progress label="Loading" />);
    expect((getByRole("progressbar") as HTMLProgressElement).hasAttribute("value")).toBe(false);
    expect(container.querySelector("[data-slot=progress-value]")).toBeNull();
  });
});
