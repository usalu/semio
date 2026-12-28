/** 🎞️ Timeline pointer ownership, rollback and phase editing.
 * @see ./🥒️.feature */
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import Ajv from "ajv";
import carDocument from "../../../../🗂️catalog/🚜️vehicles/city-car/🔣️.json";
import { sampleClip, type Asset } from "@teaching/staffage";
import schema from "../../../../🧬️schema/🚶️route/🔣️.json";
import { StaffageClock } from "@teaching/staffage-react";
import { TimelinePanel } from "../../🔨️modules/🧪️playground/🎞️timeline/🖼️panel/🟦️.tsx";
import { ArchiveProvider } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { CatalogStore } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { ArchiveStore, memoryStorage, TRACK_DEFAULTS } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { sampleFigure } from "../🧰️support/🧰️.ts";

const placement = { ...TRACK_DEFAULTS, id: "one", asset: sampleFigure.id, xM: 0, zM: 0, yawDeg: 0, mirrored: false, pick: { kind: "clip" as const, clip: "walk" }, offsetS: 0, durationS: 4, path: [{ xM: 5, zM: 0 }], phases: [{ at: 0.5, clip: "walk" }] };
const catalog = new CatalogStore({ manifest: async () => { throw new Error("unused"); }, category: async () => null });
const clocks: StaffageClock[] = [];
beforeEach(() => vi.stubGlobal("PointerEvent", class extends MouseEvent { readonly pointerId: number; constructor(type: string, init: PointerEventInit = {}) { super(type, init); this.pointerId = init.pointerId ?? 0; } }));
afterEach(() => { cleanup(); clocks.splice(0).forEach((clock) => clock.dispose()); vi.unstubAllGlobals(); });

function mounted(actor = placement, asset: Asset = sampleFigure) {
  const clock = new StaffageClock({ fps: 30, durationS: 10, playing: false, reducedMotion: true });
  clocks.push(clock);
  const onChange = vi.fn(), onSelect = vi.fn(), onDuplicate = vi.fn(() => "two"), onRemove = vi.fn();
  const view = render(<ArchiveProvider language="en" t={translator("en")} catalog={catalog} store={new ArchiveStore(memoryStorage(), ["light-solid"])}><TimelinePanel placements={[actor]} assets={new Map([[asset.id, asset]])} titleOf={() => "Figure"} timelineS={10} chosenS={10} clock={clock} selected="one" onSelect={onSelect} onChange={onChange} onTimeline={() => undefined} onDuplicate={onDuplicate} onRemove={onRemove} /></ArchiveProvider>);
  const start = view.container.querySelector<HTMLElement>("[data-bar='one']")!;
  const length = view.container.querySelector<HTMLElement>("[data-bar-end='one']")!;
  const phase = view.container.querySelector<HTMLElement>("[data-phase-boundary='0']")!;
  return { start, length, phase, clock, onChange, onSelect, onDuplicate, onRemove };
}

it("offers track actions with keyboard, pointer and a visible trigger", () => {
  const { start, length, clock, onChange, onSelect, onDuplicate, onRemove } = mounted({ ...placement, startS: 2 });
  start.focus();
  fireEvent.keyDown(start, { key: "F10", shiftKey: true });
  const menu = screen.getByRole("menu", { name: "Timeline actions for Figure" });
  const toStart = within(menu).getByRole("menuitem", { name: "Seek to track start" });
  expect(document.activeElement).toBe(toStart);
  fireEvent.keyDown(toStart, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(document.activeElement).toBe(start);
  fireEvent.contextMenu(length, { clientX: 60, clientY: 100 });
  fireEvent.click(screen.getByRole("menuitem", { name: "Seek to track end" }));
  expect(clock.timeS).toBe(6);
  const trigger = screen.getByRole("button", { name: "Timeline actions for Figure" });
  fireEvent.click(trigger);
  expect(trigger.getAttribute("aria-expanded")).toBe("true");
  fireEvent.click(screen.getByRole("menuitem", { name: "Duplicate" }));
  expect(onDuplicate).toHaveBeenCalledWith("one");
  fireEvent.click(trigger);
  fireEvent.click(screen.getByRole("menuitem", { name: "Remove" }));
  expect(onRemove).toHaveBeenCalledWith("one");
  expect(onSelect).toHaveBeenCalledWith("one");
  expect(onChange).not.toHaveBeenCalled();
});

it("shows the transition at authored playback time and labels the phase by route distance", () => {
  const car = carDocument.asset as unknown as Asset;
  const clip = car.clips.find((candidate) => candidate.id === "drive-by")!;
  const asset = { ...car, clips: [...car.clips, { ...clip, id: "second-drive" }] };
  const actor = { ...placement, asset: car.id, pick: { kind: "clip" as const, clip: clip.id }, path: [{ xM: 12, zM: 0 }], phases: [{ at: 0.25, clip: "second-drive" }], autoTiming: true, speedMS: 5, loop: false };
  const { start, phase } = mounted(actor, asset);
  const duration = Number(start.dataset.endS);
  const time = parseFloat(phase.style.left) / parseFloat(start.style.width) * duration;
  expect(time).toBeGreaterThan(0.8);
  expect(sampleClip(car, clip, time).root.x - sampleClip(car, clip, 0).root.x).toBeCloseTo(3, 3);
  expect(phase.getAttribute("aria-valuenow")).toBe("25");
});

const down = (target: Element, id: number, x = 0, button = 0) => fireEvent.pointerDown(target, { pointerId: id, clientX: x, button });
const move = (target: Element, id: number, x: number) => fireEvent.pointerMove(target, { pointerId: id, clientX: x });
const up = (target: Element, id: number, x = 0) => fireEvent.pointerUp(target, { pointerId: id, clientX: x });

it.each(["start", "length"] as const)("rolls back a cancelled or capture-lost %s gesture", (kind) => {
  const { start, length, onChange } = mounted();
  const target = kind === "start" ? start : length;
  const original = target.getAttribute("aria-valuenow");
  down(target, 1); move(target, 1, 64);
  expect(target.getAttribute("aria-valuenow")).not.toBe(original);
  fireEvent.pointerCancel(target, { pointerId: 1 });
  expect(target.getAttribute("aria-valuenow")).toBe(original);
  up(target, 1, 64);
  expect(onChange).not.toHaveBeenCalled();
  down(target, 2); move(target, 2, 64);
  fireEvent.lostPointerCapture(target, { pointerId: 2 });
  expect(target.getAttribute("aria-valuenow")).toBe(original);
  expect(onChange).not.toHaveBeenCalled();
});

it("keeps the original window pointer in control through competing events", () => {
  const { start, length, onChange } = mounted();
  down(start, 1); move(start, 1, 64);
  const preview = start.getAttribute("aria-valuenow");
  down(length, 2); move(start, 2, 160); up(start, 2, 160);
  fireEvent.pointerCancel(start, { pointerId: 2 });
  expect(start.getAttribute("aria-valuenow")).toBe(preview);
  expect(onChange).not.toHaveBeenCalled();
  up(start, 1, 64);
  expect(onChange).toHaveBeenCalledTimes(1);
  expect(onChange.mock.calls[0]![1]).toEqual({ startS: Number(preview) });
});

it("rolls back phases on cancellation and capture loss and commits only its owning pointer", () => {
  const { phase, onChange } = mounted();
  down(phase, 1); move(phase, 1, 32);
  expect(phase.getAttribute("aria-valuenow")).not.toBe("50");
  fireEvent.pointerCancel(phase, { pointerId: 1 });
  expect(phase.getAttribute("aria-valuenow")).toBe("50");
  expect(onChange).not.toHaveBeenCalled();
  down(phase, 2); move(phase, 2, 32);
  fireEvent.lostPointerCapture(phase, { pointerId: 2 });
  expect(phase.getAttribute("aria-valuenow")).toBe("50");
  down(phase, 3); move(phase, 3, 32);
  const preview = Number(phase.getAttribute("aria-valuenow"));
  down(phase, 4); move(phase, 4, 80); up(phase, 4, 80);
  expect(Number(phase.getAttribute("aria-valuenow"))).toBe(preview);
  expect(onChange).not.toHaveBeenCalled();
  up(phase, 3, 32);
  expect(onChange).toHaveBeenCalledTimes(1);
  const changed = { ...placement, ...onChange.mock.calls[0]![1] };
  expect(new Ajv().compile(schema)(changed)).toBe(true);
  expect(changed.phases[0]!.at * 100).toBeCloseTo(preview, 0);
});

it("commits the final pointer preview even when move and release are batched; keyboard still edits", () => {
  const { start, phase, onChange } = mounted();
  down(start, 1);
  act(() => { move(start, 1, 64); up(start, 1, 64); });
  expect(onChange).toHaveBeenCalledTimes(1);
  expect(onChange.mock.calls[0]![1].startS).toBeGreaterThan(0);
  fireEvent.keyDown(phase, { key: "ArrowRight" });
  expect(onChange).toHaveBeenCalledTimes(2);
  down(start, 2, 0, 2); move(start, 2, 64); up(start, 2, 64);
  expect(onChange).toHaveBeenCalledTimes(2);
});

it("releases only an owned capture and ignores capture loss from another pointer", () => {
  const { start, onChange } = mounted();
  const captured = new Set<number>();
  const setCapture = vi.fn((id: number) => captured.add(id));
  const releaseCapture = vi.fn((id: number) => captured.delete(id));
  Object.assign(start, { setPointerCapture: setCapture, hasPointerCapture: (id: number) => captured.has(id), releasePointerCapture: releaseCapture });
  down(start, 7); move(start, 7, 64);
  fireEvent.lostPointerCapture(start, { pointerId: 8 });
  expect(start.getAttribute("aria-valuenow")).toBe("1");
  up(start, 7, 64);
  fireEvent.lostPointerCapture(start, { pointerId: 7 });
  expect(setCapture).toHaveBeenCalledOnce();
  expect(releaseCapture).toHaveBeenCalledOnce();
  expect(releaseCapture).toHaveBeenCalledWith(7);
  expect(onChange).toHaveBeenCalledTimes(1);
});

it("ignores a failed pointer capture and retains batched phase edits", () => {
  const { start, phase, onChange, onSelect } = mounted();
  Object.assign(start, { setPointerCapture: () => { throw new Error("inactive pointer"); } });
  down(start, 1); move(start, 1, 64); up(start, 1, 64);
  expect(onSelect).not.toHaveBeenCalled();
  expect(onChange).not.toHaveBeenCalled();
  down(phase, 2);
  act(() => { move(phase, 2, 32); up(phase, 2, 32); });
  expect(onChange).toHaveBeenCalledTimes(1);
  expect(onChange.mock.calls[0]![1].phases[0].at).toBeGreaterThan(0.5);
});
