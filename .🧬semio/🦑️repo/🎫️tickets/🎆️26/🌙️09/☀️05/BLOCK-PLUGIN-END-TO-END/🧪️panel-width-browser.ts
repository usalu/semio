import assert from "node:assert/strict";
import { chromium } from "playwright";
import { panelWidthStyleV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/📐️panel-fit/🟦️.ts";

const browser = await chromium.launch({ channel: "chrome" });
try {
  const page = await browser.newPage();
  const cases = [
    { viewport: 1280, reserve: 112, requested: 360, content: 2000, expected: 1152 },
    { viewport: 620, reserve: 64, requested: 360, content: 2000, expected: 556 },
    { viewport: 620, reserve: 400, requested: 360, content: 20, expected: 220 },
    { viewport: 620, reserve: 0, requested: 360, content: 20, expected: 279 },
  ];
  for (const { viewport, reserve, requested, content, expected } of cases) {
    await page.setViewportSize({ width: viewport, height: 720 });
    await page.setContent('<style>body{margin:0} main{position:relative} section{position:absolute}</style><main><section><div></div></section></main>');
    const style = panelWidthStyleV1(requested, reserve ? `calc(100% - ${reserve}px)` : undefined);
    const measured = await page.locator("section").evaluate((panel, { style, reserve, content }) => {
      Object.assign(panel.style, style, { right: reserve + "px" });
      panel.querySelector("div")!.style.width = content + "px";
      const rect = panel.getBoundingClientRect();
      return { width: Math.round(rect.width), end: Math.round(window.innerWidth - rect.right) };
    }, { style, reserve, content });
    assert.deepEqual(measured, { width: expected, end: reserve });
  }
  console.log("Chromium verified viewport, chrome clearance, minimum width and missing-reserve cases");
} finally {
  await browser.close();
}
