/** 🎚️ Detailed quality controls and authored quick exports. */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { StaffageClock } from "../../🔨️modules/⏱️clock/🧱️core/🟦️.ts";
import { TRACK_DEFAULTS } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { ModelPlayground } from "../../🔨️modules/🧪️playground/🧊️model/🟦️.tsx";
import { sampleFigure } from "../🧰️support/🧰️.ts";

const calls = vi.hoisted(() => ({ save: vi.fn(), authored: vi.fn(async () => new Blob(["a"])), fine: vi.fn(async (_source: unknown, _format: unknown, _options: unknown) => new Blob(["f"])) }));
vi.mock("../../🔨️modules/🧪️playground/📤️export/🧊️model/🟦️.ts", () => ({ exportPlaygroundModel: calls.authored }));
vi.mock("../../🔨️modules/🧪️playground/📤️export/🧊️model/🎚️quality/🟦️.ts", () => ({ exportFinePlaygroundModel: calls.fine }));
vi.mock("../../🔨️modules/🧪️playground/📤️export/🟦️.ts", async (original) => ({ ...(await original<Record<string, unknown>>()), downloadBlob: calls.save }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.clearAllMocks(); });

it("uses fine geometry only for detailed GLB and FBX and hides it for JSON", async () => {
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const placement = { ...TRACK_DEFAULTS, id: "one", asset: sampleFigure.id, xM: 0, zM: 0, yawDeg: 0, mirrored: false, pick: { kind: "pose" as const, pose: "stand" }, offsetS: 0 };
  const clock = new StaffageClock({ fps: 30, durationS: 3, playing: false, reducedMotion: true });
  const view = render(<ModelPlayground placements={[placement]} assets={new Map([[sampleFigure.id, sampleFigure]])} scale={100} view="light-solid" style="realistic" camera="perspective" surface="white" language="en" clock={clock} timelineS={3} settleMs={0} />);
  await waitFor(() => expect(view.container.querySelector("[data-model-playground]")!.getAttribute("data-state")).toBe("ready"), { timeout: 60000 });
  const quality = screen.getByLabelText("Curved geometry quality") as HTMLSelectElement;
  expect(quality.value).toBe("authored");
  fireEvent.change(quality, { target: { value: "fine" } });
  fireEvent.click(screen.getByRole("button", { name: "Quick export GLB" }));
  await waitFor(() => expect(calls.authored).toHaveBeenCalledTimes(1));
  expect(calls.fine).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: /^Export$/u }));
  await waitFor(() => expect(calls.fine).toHaveBeenCalledTimes(1));
  expect(calls.save.mock.calls.at(-1)?.[0]).toContain("-fine");
  fireEvent.change(screen.getByLabelText("Format"), { target: { value: "fbx" } });
  fireEvent.click(screen.getByRole("button", { name: /^Export$/u }));
  await waitFor(() => expect(calls.fine).toHaveBeenCalledTimes(2));
  expect(calls.fine.mock.calls.at(-1)?.[1]).toBe("fbx");
  fireEvent.change(screen.getByLabelText("Format"), { target: { value: "json" } });
  expect(screen.queryByLabelText("Curved geometry quality")).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: /^Export$/u }));
  await waitFor(() => expect(calls.authored).toHaveBeenCalledTimes(2));
  expect(calls.save.mock.calls.at(-1)?.[0]).not.toContain("-fine");
  fireEvent.change(screen.getByLabelText("Format"), { target: { value: "glb" } });
  view.rerender(<ModelPlayground placements={[placement]} assets={new Map([[sampleFigure.id, sampleFigure]])} scale={100} view="light-solid" style="realistic" camera="perspective" surface="white" language="de" clock={clock} timelineS={3} settleMs={0} />);
  expect(screen.getByLabelText("Qualität gekrümmter Geometrie")).toBeTruthy();
  expect(screen.getByRole("option", { name: "Feine gekrümmte Flächen" })).toBeTruthy();
  clock.dispose();
}, 60000);
