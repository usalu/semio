/** 🖱 Measures the scroll viewport of the actual interpreter frame in a managed browser. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { createElement as element } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import "./xlsx-window-model-harness.ts";
import rows from "./xlsx-wheel-layout.json";

const { chromium, webkit } = await import("playwright");
const { UiContainerFrame } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎛️control-port/container.tsx"));
const browser = await (process.env.XLSX_BROWSER_ENGINE === "webkit" ? webkit : chromium).launch();
try {
  const page = await browser.newPage();
  for (const { host, toolbar, content, grow, viewport, wheel } of rows) {
    const record = {
      id: 1, key: "worksheet", style: {}, accessibility: {},
      layout: { kind: "stack", axis: "vertical", grow, wrap: false, gap: "none", padding: { all: "none" }, align: "stretch", justify: "start" },
      component: { type: "container", role: "panel" },
    };
    const grid = element("div", { id: "grid", style: { display: "flex", flex: "1 1 auto", minHeight: 0, flexDirection: "column" } },
      element("div", { id: "scroll", style: { flex: "1 1 auto", minHeight: 0, overflowY: "auto" } }, element("div", { style: { height: content } })));
    const markup = renderToStaticMarkup(element("main", { style: { display: "flex", flexDirection: "column", height: host } },
      element(UiContainerFrame, { record, id: "worksheet", row: true },
        element("div", { style: { height: toolbar, flexShrink: 0 } }), grid)));
    await page.setContent(markup);
    const scroll = page.locator("#scroll");
    assert.equal(await scroll.evaluate(node => node.clientHeight), viewport);
    await scroll.hover();
    await page.mouse.wheel(0, wheel);
    if (wheel) await page.waitForFunction(value => document.querySelector("#scroll")?.scrollTop === value, wheel, { timeout: 1_000 });
    assert.equal(await scroll.evaluate(node => node.scrollTop), wheel);
  }
  console.log(`The managed browser agrees with the viewport and wheel movement of all ${rows.length} frame cases`);
} finally { await browser.close(); }
