/** 📱️ Form fields stay keyboard accessible and checkbox labels activate their control.
 * @see ./🥒️.feature */
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import { CheckField, NumberField } from "../../🔨️modules/🪟️chrome/🟦️.tsx";

afterEach(cleanup);

it("supports keyboard editing and activation through the checkbox label", async () => {
  const user = userEvent.setup();
  const change = vi.fn();
  const toggle = vi.fn();
  render(<><NumberField label="Ground length" value={10} onChange={change} /><CheckField label="Loop" checked={false} onChange={toggle} /></>);
  await user.tab();
  const field = screen.getByRole("textbox", { name: "Ground length" });
  expect(document.activeElement).toBe(field);
  await user.clear(field);
  await user.type(field, "12");
  expect(change).toHaveBeenLastCalledWith(12);
  await user.click(screen.getByText("Loop"));
  expect(toggle).toHaveBeenCalledWith(true);
});
