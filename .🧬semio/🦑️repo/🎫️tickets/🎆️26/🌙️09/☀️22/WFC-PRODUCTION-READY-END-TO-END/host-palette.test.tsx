import { describe, expect, it, vi } from "vitest";
import { render, fireEvent } from "@testing-library/react";
import { HostActivity } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏳️HostActivity/🟦️.tsx";
import { BlockPalette, PALETTE_DRAG_MIME } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx";

describe("host activity and saved archive", () => {
 it("names progress and invokes the action; errors are alerts", () => {
  const run = vi.fn(); const view = render(<HostActivity message="Rendering" progress={{label:"Progress",value:2,max:4}} action={{label:"Cancel",run}} />);
  expect(view.getByRole("progressbar",{name:"Progress"}).getAttribute("value")).toBe("2"); fireEvent.click(view.getByRole("button",{name:"Cancel"})); expect(run).toHaveBeenCalledOnce();
  view.rerender(<HostActivity error message="Failed" detail="reason" />); expect(view.getByRole("alert").textContent).toContain("reason");
 });
 it("adds the chosen block to the selected step and exposes the drag MIME", () => {
  const add=vi.fn(); const view=render(<BlockPalette palette={[{blockKind:"cube",label:"Cube",iconId:"box"}]} targetStepId="step" onAdd={add} />);
  fireEvent.click(view.getByRole("button",{name:"Cube"})); expect(add).toHaveBeenCalledWith("step","cube"); expect(PALETTE_DRAG_MIME).toBe("application/x-semio-block-list-block-kind");
 });
});
