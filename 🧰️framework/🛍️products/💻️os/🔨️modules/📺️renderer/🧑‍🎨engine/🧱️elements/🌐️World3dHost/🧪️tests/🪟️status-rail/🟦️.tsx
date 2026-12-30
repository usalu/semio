import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render, within, waitFor } from "@testing-library/react";
import { dirname, resolve } from "node:path";
import { readFileSync } from "node:fs";
import { compile } from "@tailwindcss/node";
import { world3dComputeStatusV1 } from "@semio-tech/framework";
import { BufferGeometry } from "three";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️";
import { createWorldMeshLoading } from "../../⏳️mesh-loading/🟦️.ts";
import { WorldStatusRail } from "../../🪟️status-rail/🟦️.tsx";
import { WorldMeshAsset, WorldMeshLoadingContext, WorldMeshLoadingPane } from "../../⏳️mesh-loading/🟦️.tsx";
import { WorldMeshHttpStatusError } from "../../🌐️http-mesh-transfer/🟦️.ts";
import { WorldComputeStatusPane } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import { World3dRenderQualityChoice } from "../../🎚️render-quality/🎛️control/🟦️.tsx";
import { SurfaceControlStack } from "../../../🛠️ShellHelpers/🎛️surface-controls/🟦️.tsx";
import { WorldTerrainHud } from "../../../🗺️WorldTerrainLayer/🖥️hud/🟦️.tsx";
import { TerrainMapFeatures } from "../../../🗺️WorldTerrainLayer/🗺️overlays/🟦️.tsx";
import cases from "../🧫️fixtures/status-rail.json";
import compute from "../🧫️fixtures/⏳️compute-locale.json";

vi.mock("../../../🗺️WorldTerrainLayer/🗺️overlays/🪧️badge/🟦️.tsx", () => ({
  TerrainBadge: ({ name }: { name: string }) => <output>{name}</output>,
}));
afterEach(cleanup);

it("keeps an HTTP refusal out of the mesh child and retries only its source", async () => {
  const loading = createWorldMeshLoading();
  const requests: string[] = [], resets: string[] = [];
  const attempts: Array<ReturnType<typeof Promise.withResolvers<unknown>>> = [];
  const open = (url: string) => { requests.push(url); const attempt = Promise.withResolvers<unknown>(); attempts.push(attempt); return { ready: attempt.promise, release() {} }; };
  const view = render(<WorldMeshLoadingContext.Provider value={loading}>
    <WorldMeshAsset url="mesh-a" resetCache={url => resets.push(url)} openSource={open}><span>mesh child</span></WorldMeshAsset>
    <WorldMeshLoadingPane loading={loading} locale="en" />
  </WorldMeshLoadingContext.Provider>);
  expect(view.queryByText("mesh child")).toBeNull();
  await act(async () => attempts[0]!.reject(new WorldMeshHttpStatusError(404)));
  await waitFor(() => expect(within(view.container).getByText("Mesh loading failed")).toBeTruthy());
  expect(view.queryByText("mesh child")).toBeNull();
  fireEvent.click(within(view.container).getByRole("button", { name: "Retry mesh loading" }));
  expect(resets).toEqual(["mesh-a"]);
  await waitFor(() => expect(attempts).toHaveLength(2));
  await act(async () => attempts[1]!.resolve(undefined));
  await waitFor(() => expect(view.getByText("mesh child")).toBeTruthy());
  expect(requests).toEqual(["mesh-a", "mesh-a"]);
});

it("labels simultaneous contour layers in their own editor language", () => {
  const geometry = new BufferGeometry();
  const view = render(<>{Object.keys(cases.labels).map(locale =>
    <TerrainMapFeatures key={locale} locale={locale} tileWidth={10} geometry={geometry}
      tile={{ regions: [], positions: [], routes: [{ id: "contour", name: "", segments: [], label: { elevation: cases.elevation, point: [0, 0, 0] } }] }} />)}</>);
  expect(Array.from(view.container.querySelectorAll("output"), el => el.textContent)).toEqual(Object.values(cases.labels));
  geometry.dispose();
});

function panel(locale: string, actions: string[], floating = false) {
  const loading = createWorldMeshLoading();
  for (const outcome of cases.statuses) loading.enter(outcome, outcome as Parameters<typeof loading.enter>[1]);
  loading.offerAction("cancel", () => actions.push("cancel"));
  loading.offerAction("resume", () => actions.push("resume"));
  loading.offerRetry("failed", { resetCache() {}, restart: () => actions.push("retry") });
  const status = world3dComputeStatusV1(JSON.stringify(compute.status));
  const feedback = <WorldStatusRail floating={floating} style={floating ? { right: cases.inlineClearance } : undefined} data-shared-border-cell="" framed={floating}>
    <WorldMeshLoadingPane loading={loading} locale={locale} />
    <WorldComputeStatusPane status={status} locale={locale} onCancel={() => actions.push("abort")} />
  </WorldStatusRail>;
  if (floating) return <section className="absolute inset-0">{feedback}</section>;
  return <section className="absolute inset-0">
    <SurfaceControlStack><WorldTerrainHud feedback={feedback} locale={locale} anchor={<div>XYZ</div>}>
      <World3dRenderQualityChoice id={locale} level="auto" tier="medium" locale={locale} onLevel={() => {}} />
    </WorldTerrainHud></SurfaceControlStack>
  </section>;
}

it("keeps control input out of the drawing surface", () => {
  const leaked: string[] = [];
  const record = (event: { type: string }) => leaked.push(event.type);
  const view = render(<div onPointerDown={record} onPointerMove={record} onPointerUp={record} onPointerCancel={record} onClick={record} onDoubleClick={record} onContextMenu={record} onWheel={record}>
    {panel("en", [], true)}{panel("de", [])}
  </div>);
  for (const slot of ["world-view-overlay-rail", "terrain-hud", "world-render-quality"]) {
    const target = view.container.querySelector(`[data-slot="${slot}"]`)!;
    for (const type of cases.events) fireEvent(target, new Event(type, { bubbles: true }));
  }
  expect(leaked).toEqual([]);
});

it("keeps each transfer action in the originating pane when the terrain panel folds", () => {
  const first: string[] = [], second: string[] = [];
  const view = render(<>{panel("de", first)}{panel("en", second)}</>);
  const host = view.container.querySelectorAll("section")[1]!;
  fireEvent.click(within(host).getByRole("button", { name: "Terrain controls" }));
  const rail = host.querySelector<HTMLElement>('[data-slot="world-view-overlay-rail"]')!;
  expect(rail.closest("[data-shared-border-frame]")).toBeTruthy();
  for (const button of within(rail).getAllByRole("button")) fireEvent.click(button);
  expect(second).toEqual(cases.actions);
  expect(first).toEqual([]);
});

it("joins progress rows and preserves scroll and touch targets beside the terrain controls", async () => {
  const path = resolve(import.meta.dirname, "../../../../../../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css");
  const compiler = await compile(readFileSync(path, "utf8"), { base: dirname(path), from: path, onDependency: () => {} });
  const browser = await launchChromium();
  try {
    for (const { width, height, locale, touch, target } of cases.layouts) {
      const view = render(panel(locale, []));
      const floating = render(panel(locale, [], true));
      const css = compiler.build([...new Set(Array.from(document.querySelectorAll("[class]")).flatMap(el => [...el.classList]))]);
      const page = await browser.newPage({ viewport: { width, height }, hasTouch: touch });
      await page.setContent(`<div class="semio-scope">${view.container.innerHTML}</div>`);
      await page.addStyleTag({ content: css });
      await page.evaluate(() => document.fonts.ready);
      const measured = await page.evaluate(() => {
        const rail = document.querySelector<HTMLElement>('[data-slot="world-view-overlay-rail"]')!;
        const box = rail.getBoundingClientRect();
        const fold = document.querySelector<HTMLElement>('[data-slot="terrain-hud"] button[aria-expanded]')!.getBoundingClientRect();
        const buttons = [...rail.querySelectorAll("button")];
        const rows = buttons.map(button => button.closest("[data-slot^=world-]:not(button)")!.getBoundingClientRect());
        const labels = [...document.querySelectorAll("fieldset label")].map(el => el.getBoundingClientRect());
        rail.scrollTop = rail.scrollHeight;
        const last = buttons.at(-1)!.getBoundingClientRect();
        return {
          count: rows.length, joined: rows.every((r, i) => !i || Math.abs(r.top - rows[i-1]!.bottom) < 1),
          controls: labels.length === 4 && labels.every((r, i) => !i || Math.abs(r.top - labels[i-1]!.bottom) < 1),
          bounds: [box.top, box.bottom, fold.top, fold.bottom, innerHeight, rail.scrollWidth, rail.clientWidth],
          bounded: box.top >= 0 && box.bottom <= fold.top + 0.5 && fold.bottom <= innerHeight && rail.scrollWidth <= rail.clientWidth,
          reachable: last.bottom <= box.bottom + 1 && last.top >= box.top - 1,
          minimum: Math.min(...buttons.map(b => Math.min(b.offsetHeight, b.offsetWidth)), ...labels.map(r => r.height)),
        };
      });
      expect(measured, JSON.stringify({ width, height, measured })).toMatchObject({ count: cases.rows, joined: true, controls: true, bounded: true, reachable: true });
      expect(measured.minimum).toBeGreaterThanOrEqual(target);
      await page.locator(".semio-scope").evaluate((root, html) => { root.innerHTML = html; }, floating.container.innerHTML);
      const box = await page.locator('[data-slot="world-view-overlay-rail"]').boundingBox();
      expect(box!.x).toBeGreaterThanOrEqual(0);
      expect(box!.x + box!.width).toBe(width - cases.inlineClearance);
      floating.unmount();
      view.unmount();
      await page.close();
    }
  } finally { await browser.close(); }
}, 90000);
