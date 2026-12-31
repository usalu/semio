/** 🎨️ The compact public colour trigger opens the full picker and accepts keyboard changes. */
import { afterEach, expect, it, vi } from "vitest";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ColourPicker } from "@semio-tech/ui-react";

afterEach(cleanup);

it("opens a labelled compact picker and commits a keyboard adjustment", async () => {
  const pick = vi.fn();
  const user = userEvent.setup();
  render(<ColourPicker id="colour" value="#ff0000" label="Colour" swatchOnly onPick={pick} />);
  const trigger = screen.getByRole("button", { name: "Colour", description: "#ff0000" });
  expect(trigger.textContent).toBe("");
  await user.tab();
  expect(document.activeElement).toBe(trigger);
  await user.keyboard("{Enter}");
  const sliders = screen.getAllByRole("slider");
  await waitFor(() => expect(document.activeElement).toBe(sliders[0]));
  await user.tab();
  expect(document.activeElement).toBe(sliders[1]);
  await user.keyboard("{ArrowRight}");
  expect(pick).toHaveBeenCalledWith(expect.stringMatching(/^#[0-9a-f]{6}$/));
  expect(pick.mock.lastCall?.[0]).not.toBe("#ff0000");
  const input = screen.getByRole("textbox");
  await user.clear(input);
  await user.type(input, "invalid{Enter}");
  expect(input.getAttribute("aria-invalid")).toBe("true");
  expect(screen.getByRole("alert").textContent?.trim()).toBeTruthy();
});
