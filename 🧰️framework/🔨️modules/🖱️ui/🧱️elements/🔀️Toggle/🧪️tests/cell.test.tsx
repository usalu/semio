import * as React from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { Toggle } from "../🟦️.tsx";

afterEach(cleanup);

const words = { on: "On", off: "Off" } as const;

describe("Toggle cell with description and state word", () => {
  it("shows the state word and the square mark, and announces the state through aria-pressed only", () => {
    const { getByRole, container } = render(<Toggle id="t.cell" text="Pets" stateWord={words} />);
    const button = getByRole("button", { name: "Pets" });
    expect(button.getAttribute("aria-pressed")).toBe("false");
    expect(container.querySelector("[data-slot=toggle-state]")?.textContent).toBe("Off");
    expect(container.querySelector("[data-slot=toggle-state]")?.getAttribute("aria-hidden")).toBe("true");
    expect(container.querySelector("[data-slot=toggle-mark]")?.getAttribute("aria-hidden")).toBe("true");
    fireEvent.click(button);
    expect(button.getAttribute("aria-pressed")).toBe("true");
    expect(button.getAttribute("data-state")).toBe("on");
    expect(container.querySelector("[data-slot=toggle-state]")?.textContent).toBe("On");
  });

  it("describes the toggle by its second line without making it part of the name", () => {
    const { getByRole, container } = render(<Toggle id="t.desc" text="Pets" description="Shows animals in the margin" stateWord={words} defaultPressed />);
    const button = getByRole("button", { name: "Pets" });
    const description = container.querySelector("[data-slot=toggle-description]")!;
    expect(description.textContent).toBe("Shows animals in the margin");
    expect(button.getAttribute("aria-describedby")).toBe(description.id);
    expect(button.querySelector("[data-slot=inline-label]")?.textContent).toBe("Pets");
  });

  it("keeps a disabled cell fully opaque, in muted ink, and inert", () => {
    const onPressedChange = vi.fn();
    const { getByRole } = render(<Toggle id="t.off" text="Pets" description="Needs a tablet" stateWord={words} disabled onPressedChange={onPressedChange} />);
    const button = getByRole("button") as HTMLButtonElement;
    expect(button.disabled).toBe(true);
    expect(button.className).toContain("disabled:opacity-100");
    expect(button.className).toContain("disabled:text-muted-foreground");
    fireEvent.click(button);
    expect(onPressedChange).not.toHaveBeenCalled();
  });

  it("changes nothing without description and state word", () => {
    const { container, getByRole } = render(<Toggle id="t.plain" icon="x" text="Pets" />);
    expect(container.querySelector("[data-slot=toggle-mark]")).toBeNull();
    expect(container.querySelector("[data-slot=toggle-state]")).toBeNull();
    expect(container.querySelector("[data-slot=toggle-text]")).toBeNull();
    expect(getByRole("button").hasAttribute("aria-describedby")).toBe(false);
    expect(getByRole("button").className).not.toContain("disabled:opacity-100");
  });
});
