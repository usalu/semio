/** 🗂️ A measure group opens from its chevron or its label, and scrolls what it opened into the pane; clicks by `@testing-library/user-event` (third party). */
import * as React from "react";
import { render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { WindowMeasureTreeGroup, WindowMeasuresTree, windowMeasureGroupRevealV1 } from "../🟦️.tsx";
import fixture from "./🧫️reveal.json";

describe("window measure groups", () => {
  it.each(fixture.cases)("$name", ({ row, branch, scroll }) => {
    expect(windowMeasureGroupRevealV1(fixture.view, row, branch)).toBe(scroll);
  });

  it("opens and closes from the label as from the chevron", async () => {
    const view = render(<WindowMeasuresTree><WindowMeasureTreeGroup id="views" label="Camera views"><p>Scene view</p></WindowMeasureTreeGroup></WindowMeasuresTree>);
    await userEvent.click(view.getByText("Camera views"));
    expect(view.queryByText("Scene view")).not.toBeNull();
    expect(view.getByRole("button", { name: "Camera views" }).getAttribute("aria-expanded")).toBe("true");
    await userEvent.click(view.getByRole("button", { name: "Camera views" }));
    expect(view.queryByText("Scene view")).toBeNull();
    view.unmount();
  });
});
