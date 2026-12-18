import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/react";
import { Divider } from "../../🟦️.tsx";
import { SharedBorderRow } from "../../../🪢️SharedBorderRow/🟦️.tsx";

afterEach(cleanup);

describe("Divider", () => {
  it("is a separator cell with its orientation and a hidden glyph", () => {
    const { getByRole, container } = render(<SharedBorderRow><Divider glyph="·" /></SharedBorderRow>);
    const separator = getByRole("separator");
    expect(separator.getAttribute("aria-orientation")).toBe("vertical");
    expect(separator.hasAttribute("data-shared-border-cell")).toBe(true);
    expect(container.querySelector("[aria-hidden=true]")?.textContent).toBe("·");
  });

  it("supports a horizontal line and no glyph", () => {
    const { getByRole } = render(<Divider orientation="horizontal" />);
    expect(getByRole("separator").getAttribute("aria-orientation")).toBe("horizontal");
    expect(getByRole("separator").textContent).toBe("");
  });
});
