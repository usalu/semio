/** 🎚️ Controlled mounted evidence for a measure draft and a following dependent action. */
import { fireEvent, render, cleanup, waitFor } from "@semio-tech/ui-react/test";
import { afterEach, expect, it } from "vitest";
import { renderWindowMeasuresTree } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/🎚️window-measures/🟦️.tsx";

afterEach(cleanup);
const measure = () => ({ kind: "slider", id: "mask-value", label: "Mask value", value: 0, min: 0, max: 255, step: 1, onChange: { controllerId: "raster", action: "setMaskValue" } }) as never;
const key = (slider: HTMLElement) => { fireEvent.keyDown(slider, { key: "ArrowRight" }); fireEvent.keyUp(slider, { key: "ArrowRight" }); };

it("serializes a slider burst when the mounted handler stays stable", async () => {
  const calls: number[] = [], releases: Array<() => void> = [];
  const action = (entry: any) => new Promise<void>(resolve => { calls.push(entry.args.value); releases.push(resolve); });
  const view = render(renderWindowMeasuresTree([measure()], action));
  const slider = view.getByRole("slider", { name: "Mask value" });
  key(slider); key(slider);
  expect(calls).toEqual([1]);
  releases.shift()?.();
  await waitFor(() => expect(calls).toEqual([1, 2]));
  releases.shift()?.();
});

it("keeps one slider lane across a normal parent rerender", async () => {
  const calls: number[] = [];
  const releases: Array<() => void> = [];
  const action = (entry: any) => new Promise<void>(resolve => { calls.push(entry.args.value); releases.push(resolve); });
  const view = render(renderWindowMeasuresTree([measure()], action));
  const slider = view.getByRole("slider", { name: "Mask value" });
  key(slider);
  view.rerender(renderWindowMeasuresTree([measure()], entry => action(entry)));
  key(slider);
  expect(calls).toEqual([1]);
  releases.shift()?.();
  await waitFor(() => expect(calls).toEqual([1, 2]));
  releases.shift()?.();
});

it("uses the latest binding for a queued value of the same slider identity", async () => {
  const calls: string[] = [], releases: Array<() => void> = [];
  const action = (label: string) => (entry: any) => new Promise<void>(resolve => { calls.push(`${label}:${entry.args.value}`); releases.push(resolve); });
  const view = render(renderWindowMeasuresTree([measure()], action("old")));
  const slider = view.getByRole("slider", { name: "Mask value" });
  key(slider); key(slider);
  view.rerender(renderWindowMeasuresTree([measure()], action("new")));
  releases.shift()?.();
  await waitFor(() => expect(calls).toEqual(["old:1", "new:2"]));
  releases.shift()?.();
});

it("keeps a pending old-controller value out of a replacement controller", async () => {
  const calls: string[] = [], releases: Array<() => void> = [];
  const action = (entry: any) => new Promise<void>(resolve => { calls.push(`${entry.controllerId}:${entry.args.value}`); releases.push(resolve); });
  const replacement = { ...measure() as object, onChange: { controllerId: "replacement", action: "setMaskValue" } } as never;
  const view = render(renderWindowMeasuresTree([measure()], action));
  const slider = view.getByRole("slider", { name: "Mask value" });
  key(slider); key(slider);
  view.rerender(renderWindowMeasuresTree([replacement], action));
  releases.shift()?.();
  await waitFor(() => expect(calls).toEqual(["raster:1", "raster:2"]));
  releases.shift()?.();
});

