/** 📱️ Measures the form rules of `🧵️styles` in Chromium, over the markup the interpreter emits for a form, its rows and its action row. */
import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import type { Browser } from "playwright";
import { chromiumProvisioned, launchChromium } from "../🌐️chromium-launch/🟦️.ts";
import cases from "./🧫️fixtures/🔣️.json";

const styles = readFileSync(new URL("../../🧵️styles/🎨️.css", import.meta.url), "utf8");
const rules = styles.slice(styles.indexOf("/* #region 📱️Forms on phones"));
const stack = (axis: "row" | "column", children: string, attributes = "") =>
  `<div data-ui-node-id="1" data-ui-axis="${axis === "row" ? "horizontal" : "vertical"}" style="display:flex;flex-direction:${axis};flex-wrap:nowrap;gap:8px;min-width:0;min-height:0" ${attributes}>${children}</div>`;
const button = (name: string) => `<button style="height:24px;white-space:nowrap">${name}</button>`;
const questions = Array.from({ length: 14 }, (_, index) =>
  stack("column", `<p data-ui-node-id="2">Question ${index} with_an_unbreakable_identifier_that_is_far_longer_than_a_phone_is_wide_${index}</p>${stack("row", ["Very satisfied", "Somewhat satisfied", "Neither", "Dissatisfied"].map(button).join(""))}<input type="text" size="60" style="height:24px">`),
).join("");
const page = `<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><style>body{margin:0;--color-background:#fff}${rules}</style><body><div data-slot="window-dead-line-scroll" style="display:flex;flex-direction:column;height:100vh;overflow:hidden">${stack("column", `${questions}${stack("row", button("Back") + button("Next"), 'role="toolbar" id="actions"')}<svg data-shared-border-overlay></svg>`, 'role="form" aria-label="Survey"')}</div>`;

const provisioned = await chromiumProvisioned();
describe.skipIf(!provisioned)("forms on phones", () => {
  let browser: Browser;
  beforeAll(async () => {
    browser = await launchChromium();
  }, 60_000);
  afterAll(async () => {
    await browser?.close();
  });

  for (const entry of cases.widths) {
    test(entry.name, async () => {
      const context = await browser.newContext({ viewport: { width: entry.width, height: entry.height }, hasTouch: entry.touch, isMobile: entry.touch });
      const tab = await context.newPage();
      await tab.setContent(page);
      const measured = await tab.evaluate(() => {
        const boxes = (selector: string) => [...document.querySelectorAll(selector)].map((element) => element.getBoundingClientRect());
        const actions = () => document.getElementById("actions")!.getBoundingClientRect();
        const atTop = actions().bottom;
        document.querySelector('[data-slot="window-dead-line-scroll"]')!.scrollTop = 600;
        const scrolled = actions().bottom;
        return {
          scrollWidth: document.documentElement.scrollWidth,
          smallest: Math.min(...boxes("button, input[type=text]").map((box) => box.height)),
          columns: new Set(boxes('[role="form"] > div > [data-ui-axis="horizontal"]:first-of-type > button').slice(0, 4).map((box) => Math.round(box.left))).size,
          actions: boxes('#actions > button').map((box) => Math.round(box.top)),
          atTop,
          scrolled,
        };
      });
      await context.close();
      expect(measured.scrollWidth).toBeLessThanOrEqual(entry.width);
      expect(measured.smallest).toBeGreaterThanOrEqual(entry.target);
      if (entry.columns > 0) expect(measured.columns).toBe(entry.columns);
      expect(new Set(measured.actions).size).toBe(1);
      expect(measured.atTop).toBeLessThanOrEqual(entry.height);
      expect(measured.scrolled).toBeLessThanOrEqual(entry.height);
    }, 60_000);
  }
});
