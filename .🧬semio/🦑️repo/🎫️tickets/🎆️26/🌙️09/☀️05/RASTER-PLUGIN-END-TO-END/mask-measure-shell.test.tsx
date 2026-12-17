/** 🎚️ Mounted shell ordering with a controlled actor ingress. */
import { createElement } from "react";
import { cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";

const port = vi.hoisted(() => ({ run: vi.fn() }));
vi.mock("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts", () => ({ runShellInput: port.run }));
import { useShellActions } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts";
import { renderWindowMeasuresTree } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/🎚️window-measures/🟦️.tsx";
import { WINDOW_MEASURE_SETTLEMENT } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛑️extension-io/🟦️.ts";

afterEach(() => { cleanup(); port.run.mockReset(); });
const session = (instanceId: number) => ({ pluginId: "raster", instanceId, app: { id: "paint", controllerId: "raster" }, viewState: {} });
const measure = { kind: "slider", id: "mask-value", label: "Mask value", value: 0, min: 0, max: 255, step: 1, onChange: { controllerId: "raster", action: "setMaskValue" } } as never;
const key = (slider: HTMLElement) => { fireEvent.keyDown(slider, { key: "ArrowRight" }); fireEvent.keyUp(slider, { key: "ArrowRight" }); };

it("holds dependent input for the same captured instance while allowing another instance through", async () => {
  let releaseFirst = () => {};
  const first = new Promise<void>(resolve => { releaseFirst = resolve; });
  const calls: Array<{ instance: number; action: string; value?: number; symbol: boolean }> = [];
  const values = new Map<number, number>(), consumed: Array<[number, number | undefined]> = [];
  const queues = new Map<number, Promise<void>>();
  const core: any = {
    sessionRef: { current: session(1) }, session: session(1), hostMode: false,
    activeWindowIdRef: { current: "paint" }, spawnedIdsRef: { current: [] }, contributorInstancesRef: { current: new Map() }, loadedPluginsRef: { current: [] },
    captureDialogOrigin: () => ({}), captureEffectOwner: (target: unknown) => ({ session: target }),
    clipboardQueue: { run: (_action: unknown, task: () => unknown) => task() },
    inputLedgerRef: { current: { issue: (action: unknown) => ({ action, provenance: { inputSeq: 1, windowId: "paint", origin: "user" } }), settle: () => true } },
  };
  port.run.mockImplementation(({ requested, requiredOperationOwner }: any) => {
    const target = requiredOperationOwner?.session ?? core.sessionRef.current;
    const instance = target.instanceId, action = requested.action, value = requested.args?.value;
    calls.push({ instance, action, value, symbol: WINDOW_MEASURE_SETTLEMENT in requested });
    const task = (queues.get(instance) ?? Promise.resolve()).then(async () => {
      if (action === "setMaskValue") { if (value === 1) await first; values.set(instance, value); }
      else if (action === "bucket") consumed.push([instance, values.get(instance)]);
    });
    queues.set(instance, task);
    return task.then(() => ({ kind: "applied" }));
  });
  let send!: (action: any) => Promise<unknown>;
  function Harness() { const shell = useShellActions(core); send = shell.onActionStable; return createElement("div", null, renderWindowMeasuresTree([measure], shell.onActionStable)); }
  const view = render(createElement(Harness));
  const slider = view.getByRole("slider", { name: "Mask value" });
  key(slider); key(slider);
  expect(slider.getAttribute("aria-valuenow")).toBe("2");
  expect(slider.closest('[data-slot="slider"]')?.getAttribute("data-published-value")).toBe("0");
  expect(calls.map(call => [call.instance, call.action, call.value])).toEqual([[1, "setMaskValue", 1]]);
  const dependent = send({ controllerId: "raster", action: "bucket" });
  core.sessionRef.current = session(2);
  await send({ controllerId: "raster", action: "bucket" });
  expect(calls.map(call => [call.instance, call.action, call.value])).toEqual([[1, "setMaskValue", 1], [2, "bucket", undefined]]);
  releaseFirst();
  await dependent;
  await waitFor(() => expect(consumed).toContainEqual([1, 2]));
  expect(calls.map(call => [call.instance, call.action, call.value])).toEqual([[1, "setMaskValue", 1], [2, "bucket", undefined], [1, "setMaskValue", 2], [1, "bucket", undefined]]);
  expect(calls.every(call => !call.symbol)).toBe(true);
});
