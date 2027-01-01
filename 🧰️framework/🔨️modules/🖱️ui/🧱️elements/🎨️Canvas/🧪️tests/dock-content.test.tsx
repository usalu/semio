import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { chromiumProvisioned, launchChromium } from "../../../🧪️tests/🌐️chromium-launch/🟦️";
import { expect, it } from "vitest";
import { Canvas, Layout, Mode, Panel, Tabs, TabsList, TabsTrigger } from "@semio-tech/ui-react";
import rows from "./dock-content.cases.json";
import { ModeDockStack } from "../⚓️dock/🟦️.tsx";

it("keeps document metadata on the inactive dock tab when its body is unmounted", () => {
  const identity = rows.find(row => row.inactiveTab)?.inactiveTab;
  expect(identity).toBeDefined();
  const windows = [
    { id: "scene", iconId: "app-window" as const, children: <div /> },
    { id: "other", iconId: "app-window" as const, children: <div id="inactive-body" />, tabDataAttributes: { "data-dock-owner": identity! } },
  ];
  const layout = { kind: "stack" as const, activeWindowId: "scene", children: windows.map(({ id }) => ({ kind: "window" as const, windowKindId: id })) };
  const markup = renderToStaticMarkup(<Canvas><Mode windows={windows} activeWindowId="scene" layout={layout} /></Canvas>);
  const tab = markup.match(/<div[^>]*data-slot="mode-dock-tab"[^>]*data-window-id="other"[^>]*>/u)?.[0];
  expect(tab).toContain(`data-dock-owner="${identity}"`);
  expect(markup).not.toContain('id="inactive-body"');
  expect(markup).not.toContain("tabDataAttributes");
});

it("keeps the mounted app window, tab strips and active content inside their frame", async context => {
  const executablePath = process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH;
  if (!executablePath && !(await chromiumProvisioned())) context.skip("Chromium is unavailable");
  const stylesheet = resolve(import.meta.dirname, "../../../🎨️styling/🖌️ui/🎨️.css");
  const compiler = await compile(await readFile(stylesheet, "utf8"), { base: dirname(stylesheet), onDependency() {} });
  const browser = await launchChromium({ executablePath });
  try {
    const page = await browser.newPage();
    async function show(markup: string, layout = "") {
      const classes = [...markup.matchAll(/class="([^"]*)"/g)].flatMap(match => match[1].split(/\s+/));
      await page.setContent(`<style>${compiler.build(classes)} ${layout}</style>${markup}`);
    }
    for (const row of rows) {
      const content = row.layout === "scroll" ? <div data-slot="window-dead-line-scroll" /> : <div data-window-content-layout={row.layout} />;
      const windows = [{id: "scene", iconId: "app-window" as const, children: content}, {id: "other", iconId: "app-window" as const, children: <div />}];
      const layout = {kind: "stack" as const, activeWindowId: "scene", children: windows.map(({id}, i) => ({kind: "window" as const, windowKindId: id, corner: i ? "bottomRight" as const : "topLeft" as const}))};
      const markup = renderToStaticMarkup(<Canvas><Mode windows={windows} activeWindowId="scene" layout={layout} /></Canvas>);
      await show(markup, '[data-slot="mode-dock-stack"]{height:180px;width:240px;--window-frame-top-clearance:24px!important;--window-frame-bottom-clearance:18px!important}');
      const frame = await page.locator('[data-slot="mode-dock-stack"]').boundingBox();
      const win = await page.locator('[data-slot="window"]').boundingBox();
      const pane = await page.locator('[data-slot="window-body"] > [data-slot="pane-host-root"]').boundingBox();
      expect(win, row.layout).toEqual(frame);
      expect(pane!.y - frame!.y).toBe(row.start);
      expect(frame!.y + frame!.height - pane!.y - pane!.height).toBe(row.end);
    }
    const tabs = Array.from({length: 8}, (_, i) => ({kind: "leaf" as const, id: String(i), name: "Inspection " + i, icon: () => <span />, trees: []}));
    const panelMarkup = renderToStaticMarkup(<Panel anchor="top-right" visible size={150} tabBarHost="chrome" tabs={tabs} />);
    await show(panelMarkup);
    const box = await page.locator('[data-slot="panel"]').boundingBox();
    const chip = await page.locator('[data-slot="panel"] [data-window-frame-chip]').first().boundingBox();
    expect(chip!.x).toBeGreaterThanOrEqual(box!.x);
    expect(chip!.x + chip!.width).toBeLessThanOrEqual(box!.x + box!.width);
    await show(renderToStaticMarkup(<Layout mobile mobilePanel={{ visible: true, tabs }} canvas={<div />} />),
      '[data-panel="mobilePanel"]{width:240px;height:180px}');
    const mobile = page.locator('[data-panel="mobilePanel"]');
    const mobileFrame = await mobile.locator("[data-window-frame]").first().boundingBox();
    expect(await mobile.locator('[data-slot="scroll-area"]').first().boundingBox()).toEqual(mobileFrame);
    expect(await mobile.locator("[data-window-frame-chip] [data-tab-id]").count()).toBe(tabs.length);
    for (const orientation of ["horizontal", "vertical"] as const) {
      const markup = renderToStaticMarkup(<Tabs orientation={orientation}><TabsList>{Array.from({length: 8}, (_, i) => <TabsTrigger key={i} value={String(i)}>Window {i}</TabsTrigger>)}</TabsList></Tabs>);
      await show(markup, '[data-slot="tabs"]{width:120px;max-height:100px}');
      const frame = await page.locator('[data-slot="tabs"]').boundingBox();
      const tabs = await page.getByRole("tablist").boundingBox();
      expect(tabs!.height).toBeGreaterThan(0);
      expect(tabs!.height).toBeLessThanOrEqual(frame!.height);
      expect(tabs!.width).toBeLessThanOrEqual(frame!.width);
    }
  } finally { await browser.close(); }
}, 60000);

it("keeps mobile dock tab targets accessible within a scrollable strip", async context => {
  const executablePath = process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH;
  if (!executablePath && !(await chromiumProvisioned())) context.skip("Chromium is unavailable");
  const stylesheet = resolve(import.meta.dirname, "../../../🎨️styling/🖌️ui/🎨️.css");
  const compiler = await compile(await readFile(stylesheet, "utf8"), { base: dirname(stylesheet), onDependency() {} });
  const browser = await launchChromium({ executablePath });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
    const windows = Array.from({ length: 8 }, (_, i) => ({ id: String(i), title: `Window ${i}`, iconId: "app-window" as const, children: <div /> }));
    const node = { kind: "stack" as const, activeWindowId: "0", children: windows.map(({ id }) => ({ kind: "window" as const, windowKindId: id, corner: "topLeft" as const })) };
    for (const mobile of [true, false]) {
      const markup = renderToStaticMarkup(<Canvas><div data-slot="mode" data-mobile={mobile ? "true" : undefined}><ModeDockStack stackPath={[]} node={node} windowsById={new Map(windows.map(window => [window.id, window]))} activeWindowId="0" mobile={mobile} /></div></Canvas>);
      const classes = [...markup.matchAll(/class="([^"]*)"/g)].flatMap(match => match[1].split(/\s+/));
      await page.setContent(`<style>${compiler.build(classes)} [data-slot="mode-dock-stack"]{width:390px;height:400px}</style>${markup}`);
      const tab = await page.getByRole("tab").first().boundingBox();
      const close = await page.locator('[data-slot="mode-dock-tab-close"]').first().boundingBox();
      const strip = page.locator('[data-slot="mode-dock-tabs"]');
      const bounds = await strip.boundingBox();
      expect(bounds!.width).toBeLessThanOrEqual(390);
      if (mobile) {
        expect(tab!.height).toBeGreaterThanOrEqual(44);
        expect(tab!.width).toBeGreaterThanOrEqual(44);
        expect(close!.height).toBeGreaterThanOrEqual(44);
        expect(close!.width).toBeGreaterThanOrEqual(44);
        expect(await strip.evaluate(element => element.scrollWidth > element.clientWidth)).toBe(true);
      } else {
        expect(close!.width).toBeLessThan(44);
      }
    }
  } finally { await browser.close(); }
}, 60000);
