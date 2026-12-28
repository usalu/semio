/** 🏷️ JSON filenames follow the document actually exported.
 * @see ./🥒️.feature */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { StaffageClock } from "../../🔨️modules/⏱️clock/🧱️core/🟦️.ts";
import { TRACK_DEFAULTS } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { ModelPlayground } from "../../🔨️modules/🧪️playground/🧊️model/🟦️.tsx";
import { sampleFigure } from "../🧰️support/🧰️.ts";

const calls = vi.hoisted(() => ({ save: vi.fn((_filename: string, _blob: Blob) => {}), encode: vi.fn(async (_document: unknown, _format: unknown, _options: unknown) => new Blob(["{}"], { type: "application/json" })) }));
vi.mock("../../🔨️modules/🧪️playground/📤️export/🧊️model/🟦️.ts", () => ({ exportPlaygroundModel: calls.encode }));
vi.mock("../../🔨️modules/🧪️playground/📤️export/🟦️.ts", async (original) => ({ ...(await original<Record<string, unknown>>()), downloadBlob: calls.save }));
beforeEach(() => { calls.save.mockClear(); calls.encode.mockClear(); vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null); });
afterEach(() => { cleanup(); vi.restoreAllMocks(); });

it("keeps quick and detailed JSON names independent of a previously selected representation", async () => {
  const placement = { ...TRACK_DEFAULTS, id: "one", asset: sampleFigure.id, xM: 0, zM: 0, yawDeg: 0, mirrored: false, pick: { kind: "pose" as const, pose: "stand" }, offsetS: 0 };
  const clock = new StaffageClock({ fps: 30, durationS: 3, playing: false, reducedMotion: true });
  const view = render(<ModelPlayground placements={[placement]} assets={new Map([[sampleFigure.id, sampleFigure]])} scale={100} view="light-solid" style="realistic" camera="perspective" surface="white" language="en" clock={clock} timelineS={3} settleMs={0} />);
  await waitFor(() => expect(view.container.querySelector("[data-model-playground]")!.getAttribute("data-state")).toBe("ready"), { timeout: 60000 });
  fireEvent.change(screen.getByLabelText("Representation"), { target: { value: "forces" } });
  fireEvent.click(screen.getByRole("button", { name: /^Export$/u }));
  await waitFor(() => expect(calls.save).toHaveBeenCalledTimes(1));
  expect(calls.save.mock.calls[0]![0]).toBe("staffage-playground_forces_1-100-t0p00-3p00.glb");
  expect(calls.encode.mock.calls[0]![2]).toMatchObject({ scene: "s100-structure", variant: "forces" });
  calls.save.mockClear();
  calls.encode.mockClear();
  fireEvent.change(screen.getByLabelText("Format"), { target: { value: "json" } });
  fireEvent.click(screen.getByRole("button", { name: /^Export$/u }));
  await waitFor(() => expect(calls.save).toHaveBeenCalledTimes(1));
  expect(calls.save.mock.calls[0]![0]).toBe("staffage-playground_1-100-t0p00-3p00.json");
  expect(calls.encode.mock.calls[0]![2]).toMatchObject({ range: { startS: 0, endS: 3, fps: 30 } });
  expect(calls.encode.mock.calls[0]![2]).not.toHaveProperty("scene");
  expect(calls.encode.mock.calls[0]![2]).not.toHaveProperty("variant");
  fireEvent.click(screen.getByRole("button", { name: "Quick export formats" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "JSON" }));
  await waitFor(() => expect(calls.save).toHaveBeenCalledTimes(2));
  expect(calls.save.mock.calls[1]![0]).toBe("staffage-playground_1-100.json");
  expect(calls.encode.mock.calls[1]![2]).not.toHaveProperty("scene");
  expect(calls.encode.mock.calls[1]![2]).not.toHaveProperty("variant");
  expect(calls.encode.mock.calls[1]![2]).not.toHaveProperty("range");
  clock.dispose();
}, 60000);
