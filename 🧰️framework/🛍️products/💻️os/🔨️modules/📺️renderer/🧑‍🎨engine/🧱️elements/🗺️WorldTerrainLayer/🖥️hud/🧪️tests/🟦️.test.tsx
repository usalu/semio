// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, within } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { useState } from "../../../⚛️react-port/🟦️.ts";
import { WorldTerrainHud } from "../🟦️.tsx";
import { WorldTerrainLegend } from "../../🧭️legend/🟦️.tsx";
import { WorldTerrainWaterControl } from "../../🌊️water/🪧️control/🟦️.tsx";
import { WorldTerrainCompass } from "../../🧭️compass/🪧️control/🟦️.tsx";
import { WorldTerrainReadoutLine } from "../../🎯️readout/🪧️line/🟦️.tsx";
import { WorldTerrainStatusLine } from "../../🚦️load-status/🪧️line/🟦️.tsx";
import { createTerrainReadoutStore } from "../../🎯️readout/🟦️.ts";
import { createTerrainStatusStore, type TerrainLoadStatus } from "../../🚦️load-status/🟦️.ts";
import { createTerrainCompassStore } from "../../🧭️compass/🟦️.ts";
import type { TerrainWater } from "../../🌊️water/🟦️.ts";
import grid from "../../📏️measure/🧪️tests/🔣️.json";
import cases from "./terrain-hud.json";

const terrainJson = JSON.stringify({ elevationGrid: grid.grid, displayMode: "slope" });
afterEach(cleanup);

it.each(cases.layouts)("groups the terrain controls in two bounded rows at $width", ({ locale }) => {
  const compass = createTerrainCompassStore(), readout = createTerrainReadoutStore(), status = createTerrainStatusStore();
  const pilot = vi.fn(), wheel = vi.fn();
  compass.pilot(pilot);
  status.publish(cases.status as TerrainLoadStatus);
  readout.publish({ ...cases.readout, point: [cases.readout.point[0]!, cases.readout.point[1]!] });
  function Panel() {
    const [water, setWater] = useState<TerrainWater>({ level: null });
    return <div onWheel={wheel}><WorldTerrainHud locale={locale} anchor={<>
      <WorldTerrainStatusLine locale={locale} store={status} />
      <WorldTerrainReadoutLine locale={locale} store={readout} />
      <WorldTerrainCompass locale={locale} store={compass} hostRef={{ current: null }} />
    </>}>
      <WorldTerrainLegend locale={locale} terrainJson={terrainJson}>
        <WorldTerrainWaterControl locale={locale} terrainJson={terrainJson} water={water} onWater={setWater} />
      </WorldTerrainLegend>
    </WorldTerrainHud></div>;
  }
  const view = render(<Panel />);
  const slot = (name: string) => view.container.querySelector<HTMLElement>(`[data-slot="terrain-${name}"]`)!;
  for (const name of ["hud-scroll", "hud-anchor"]) {
    expect(slot(name)?.classList.contains("overflow-y-auto"), name).toBe(true);
    expect(slot(name).hasAttribute("data-shared-border-cell")).toBe(true);
    fireEvent.wheel(slot(name));
  }
  expect(wheel).not.toHaveBeenCalled();
  const fold = view.container.querySelector("details")!;
  fold.open = true;
  fireEvent.click(view.getByRole("checkbox"));
  expect((view.getByRole("slider") as HTMLInputElement).valueAsNumber).toBe(cases.level);
  fireEvent.change(view.getByRole("spinbutton"), { target: { value: "157.5" } });
  expect(view.getByRole("slider").getAttribute("aria-valuetext")).toBe("157.5 m");
  for (const name of ["water-control", "compass", "readout", "load-status"]) expect(slot(name).hasAttribute("data-shared-border-cells"), name).toBe(true);
  for (const button of within(slot("compass")).getAllByRole("button")) fireEvent.click(button);
  expect(pilot.mock.calls.flat()).toEqual(cases.views);
  const toggle = view.getByRole("button", { name: cases.labels[locale as keyof typeof cases.labels] });
  fireEvent.click(toggle);
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
  expect(view.queryByRole("slider")).toBeNull();
  fireEvent.click(toggle);
  expect(view.getByRole("slider").getAttribute("aria-valuetext")).toBe("157.5 m");
  act(() => status.publish(null));
  expect(slot("load-status").classList.contains("sr-only")).toBe(true);
});

it.each(cases.layouts)("clears only bottom window chrome under its own column at $width", ({ width, height, locale }) => {
  const size = Math.min(width, cases.dock.hudInlineSize);
  const dockWidth = Math.min(width, cases.dock.inlineSize);
  const getRect = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
    if (this.dataset.slot === "terrain-hud") return new DOMRect(width - size, 20, size, height - 20);
    if (this.hasAttribute("data-window-frame-chip")) return new DOMRect(0, height - cases.dock.height, dockWidth, cases.dock.height);
    return new DOMRect(0, 0, width, height);
  });
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  try {
    const view = render(<div data-slot="window-body">
      <WorldTerrainHud locale={locale} anchor={<span>XYZ</span>}><span>{cases.labels[locale as keyof typeof cases.labels]}</span></WorldTerrainHud>
      <button type="button" data-window-frame-chip="" data-dock="bottom">Dock</button>
    </div>);
    const hud = view.container.querySelector<HTMLElement>('[data-slot="terrain-hud"]')!;
    const expected = dockWidth > width - size ? cases.dock.height : 0;
    expect(hud.style.paddingBottom).toBe(`${expected}px`);
    view.unmount();
  } finally { getRect.mockRestore(); vi.unstubAllGlobals(); }
});
