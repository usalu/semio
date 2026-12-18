import * as React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Radio, RadioGroup } from "../../🟦️.tsx";

afterEach(cleanup);

const group = (props: Partial<React.ComponentProps<typeof RadioGroup>> = {}) => (
  <RadioGroup aria-label="Level" name="level" {...props}>
    <Radio value="easy" label="Easy" description="Short tasks" />
    <Radio value="hard" label="Hard" description="Long tasks" />
    <Radio value="expert" label="Expert" disabled reason="Unlocks after Hard" />
  </RadioGroup>
);

describe("Radio", () => {
  it("is a named radiogroup of native radios in cells of one shared-border frame", () => {
    const { getByRole, getAllByRole, container } = render(group({ defaultValue: "easy" }));
    const row = getByRole("radiogroup", { name: "Level" });
    expect(row.hasAttribute("data-shared-border-frame")).toBe(true);
    expect(row.hasAttribute("data-shared-border-cells")).toBe(true);
    expect(row.getAttribute("aria-orientation")).toBe("vertical");
    const radios = getAllByRole("radio") as HTMLInputElement[];
    expect(radios.map(radio => radio.type)).toEqual(["radio", "radio", "radio"]);
    const cells = [...container.querySelectorAll("[data-slot=radio]")];
    expect(cells.every(cell => cell.parentElement === row && cell.hasAttribute("data-shared-border-cell"))).toBe(true);
    expect(cells.map(cell => cell.getAttribute("data-state"))).toEqual(["active", "inactive", "inactive"]);
    expect(radios.map(radio => radio.checked)).toEqual([true, false, false]);
  });

  it("has one tab stop: the chosen radio, else the first enabled one", () => {
    const first = render(group());
    expect((first.getAllByRole("radio") as HTMLInputElement[]).map(radio => radio.tabIndex)).toEqual([0, -1, -1]);
    cleanup();
    const chosen = render(group({ defaultValue: "hard" }));
    expect((chosen.getAllByRole("radio") as HTMLInputElement[]).map(radio => radio.tabIndex)).toEqual([-1, 0, -1]);
  });

  it("describes a radio by its description, or by the reason while it is disabled, without dimming it", () => {
    const { getByRole, container } = render(group());
    const describedBy = (name: string) => container.ownerDocument.getElementById(getByRole("radio", { name }).getAttribute("aria-describedby")!)?.textContent;
    expect(describedBy("Easy")).toBe("Short tasks");
    expect(describedBy("Expert")).toBe("Unlocks after Hard");
    expect((getByRole("radio", { name: "Expert" }) as HTMLInputElement).disabled).toBe(true);
    const disabledCell = container.querySelector("[data-slot=radio][data-disabled]")!;
    expect(disabledCell.className).toContain("text-muted-foreground");
    expect(disabledCell.className).not.toContain("opacity");
  });

  it("proposes the chosen value for click and for arrow keys, and follows a controlled value", async () => {
    const onValueChange = vi.fn();
    const { getByRole, rerender } = render(group({ value: "easy", onValueChange }));
    fireEvent.click(getByRole("radio", { name: "Hard" }));
    expect(onValueChange).toHaveBeenLastCalledWith("hard");
    expect((getByRole("radio", { name: "Easy" }) as HTMLInputElement).checked).toBe(true);
    const user = userEvent.setup();
    getByRole("radio", { name: "Easy" }).focus();
    await user.keyboard("{ArrowDown}");
    expect(onValueChange).toHaveBeenLastCalledWith("hard");
    expect(document.activeElement).toBe(getByRole("radio", { name: "Hard" }));
    rerender(group({ value: "hard", onValueChange }));
    expect((getByRole("radio", { name: "Hard" }) as HTMLInputElement).checked).toBe(true);
  });

  it("does not propose the value that is already chosen", () => {
    const onValueChange = vi.fn();
    const { getByRole } = render(group({ defaultValue: "easy", onValueChange }));
    fireEvent.click(getByRole("radio", { name: "Easy" }));
    expect(onValueChange).not.toHaveBeenCalled();
  });

  it("submits the chosen value with a form and disables every radio with the group", () => {
    const { container, getAllByRole, rerender } = render(<form>{group({ defaultValue: "hard" })}</form>);
    expect(new FormData(container.querySelector("form")!).get("level")).toBe("hard");
    rerender(<form>{group({ defaultValue: "hard", disabled: true })}</form>);
    expect((getAllByRole("radio") as HTMLInputElement[]).every(radio => radio.disabled)).toBe(true);
  });

  it("lays horizontal groups out as a row and refuses a Radio outside a group", () => {
    const { getByRole } = render(group({ orientation: "horizontal" }));
    expect(getByRole("radiogroup").getAttribute("data-orientation")).toBe("horizontal");
    cleanup();
    const error = vi.spyOn(console, "error").mockImplementation(() => undefined);
    expect(() => render(<Radio value="x" label="x" />)).toThrow(/RadioGroup/u);
    error.mockRestore();
  });

  it("keeps the additions of the stylesheet square and unshadowed", () => {
    const css = readFileSync(resolve(import.meta.dirname, "../../../../🎨️styling/🖌️ui/🎨️.css"), "utf8");
    const block = css.slice(css.indexOf("#region course-neutral additions"));
    expect(block).toContain('[data-slot="radio-input"]');
    expect(block).not.toMatch(/border-radius|box-shadow|text-shadow|drop-shadow/u);
  });
});
