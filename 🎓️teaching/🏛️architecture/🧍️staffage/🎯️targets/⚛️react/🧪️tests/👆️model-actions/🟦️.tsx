import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { VIEWS } from "@teaching/staffage";
import { StaffageClock } from "../../🔨️modules/⏱️clock/🧱️core/🟦️.ts";
import { TRACK_DEFAULTS } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { ModelPlayground } from "../../🔨️modules/🧪️playground/🧊️model/🟦️.tsx";
vi.mock("../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts", () => ({ ModelViewer: class { on() {} dispose() {} requestRender() {} seek() {} } }));
afterEach(cleanup);
it("opens selected 3D placement actions from a visible button", () => {
  const remove = vi.fn();
  const placement = { ...TRACK_DEFAULTS, id: "one", asset: "walker", xM: 0, zM: 0, yawDeg: 0, pick: null, offsetS: 0, mirrored: false };
  const clock = new StaffageClock({ playing: false });
  render(<ModelPlayground placements={[placement]} assets={new Map()} scale={100} view={VIEWS[0]!} style="realistic" camera="front" surface="white" language="en" clock={clock} timelineS={10} selected="one" onRemove={remove} />);
  const button = screen.getByRole("button", { name: "Placement actions" });
  fireEvent.click(button);
  fireEvent.keyDown(screen.getByRole("menu"), { key: "Escape" });
  expect(document.activeElement).toBe(button);
  fireEvent.click(button);
  fireEvent.click(screen.getByRole("menuitem", { name: "Remove" }));
  expect(remove).toHaveBeenCalledWith("one");
});
it("keeps controls out of the 3D toolbar without a selection", () => {
  const clock = new StaffageClock({ playing: false });
  render(<ModelPlayground placements={[]} assets={new Map()} scale={100} view={VIEWS[0]!} style="realistic" camera="front" surface="white" language="de" clock={clock} timelineS={10} selected={null} />);
  expect(screen.queryByRole("button", { name: "Aktionen für Platzierung" })).toBeNull();
});
