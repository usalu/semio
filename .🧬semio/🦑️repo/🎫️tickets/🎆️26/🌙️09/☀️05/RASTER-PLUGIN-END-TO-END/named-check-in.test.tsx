import React from "react";
import { render, screen, fireEvent, cleanup } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { NamedCheckInDialog } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/✅️check-in-sync/📝️named-check-in/🟦️.tsx";

afterEach(cleanup);
it("submits a named checkpoint, cancels cleanly and refuses a retired owner", () => {
  const submit = vi.fn(), close = vi.fn();
  const view = render(<NamedCheckInDialog locale="en" current={() => true} submit={submit} close={close} />);
  fireEvent.change(screen.getByRole("textbox", { name: /message/i }), { target: { value: "Raster checkpoint A" } });
  fireEvent.click(screen.getByRole("button", { name: "Check In" }));
  expect(submit).toHaveBeenCalledWith("Raster checkpoint A");
  expect(close).toHaveBeenCalledTimes(1);
  view.rerender(<NamedCheckInDialog locale="en" current={() => false} submit={submit} close={close} />);
  fireEvent.click(screen.getByRole("button", { name: "Check In" }));
  expect(submit).toHaveBeenCalledTimes(1);
  fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
  expect(close).toHaveBeenCalledTimes(3);
});

it("focuses the localized message and Escape cancels without committing", () => {
  const submit = vi.fn(), close = vi.fn();
  render(<NamedCheckInDialog locale="de" current={() => true} submit={submit} close={close} />);
  const input = screen.getByRole("textbox", { name: "Checkpoint-Nachricht" });
  expect(document.activeElement).toBe(input);
  fireEvent.keyDown(input, { key: "Escape" });
  expect(close).toHaveBeenCalledOnce();
  expect(submit).not.toHaveBeenCalled();
});
