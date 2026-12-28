// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToStaticMarkup } from "react-dom/server";
import { compile } from "@tailwindcss/node";
import { expect, it } from "vitest";
import { DEFAULT_UI_DRIVER, UiDriverProvider } from "@semio-tech/ui-react";
import { blockListPresentationFixture as fixture } from "@semio-tech/ui/testing/fixtures";
import { BlockListHost } from "../../🧱️elements/🧩️BlockListHost/🟦️.tsx";
import { launchChromium } from "../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { observeFixtureStyles } from "../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/styles.ts";
import viewport from "./viewport.json";

it("joins independently scrolling steps and grouped block choices in narrow and wide panes", async () => {
  const base = resolve(import.meta.dirname, "../../../../../../../🔨️modules/🖱️ui/🧵️styles");
  const theme = await compile(readFileSync(resolve(base, "🎨️.css"), "utf8"), { base, onDependency() {} });
  const palette = Array.from({ length: viewport.entries }, (_, i) => ({
    ...fixture.palette[0], blockKind: String(i), label: "Platzierungsvorschläge " + i, group: "Einstellungen",
  }));
  const node = { surfaceId: "form-design", controllerId: "forms", blockList: { steps: fixture.steps, palette } };
  const markup = renderToStaticMarkup(<UiDriverProvider driver={DEFAULT_UI_DRIVER}><BlockListHost node={node as never} onAction={() => {}} /></UiDriverProvider>);
  const browser = await launchChromium();
  try {
    for (const device of ["desktop", "coarse", "tablet"]) {
      const touch = device !== "desktop";
      const page = await browser.newPage({ hasTouch: device === "coarse" });
      await page.setContent(`<!doctype html><html lang="de"><body class="semio-scope" data-ui-device="${device}"><main style="position:fixed;inset:0">${markup}</main></body></html>`);
      const settle = await observeFixtureStyles(page, theme);
      for (const [width, height] of viewport.sizes) {
        await page.setViewportSize({ width: width!, height: height! });
        await settle();
        const result = await page.evaluate(() => {
          const host = document.querySelector<HTMLElement>(".semio-block-list-host")!;
          const list = host.querySelector<HTMLElement>("[data-block-list-scroll]")!;
          const choices = host.querySelector<HTMLElement>("[data-block-palette-scroll]")!;
          const palette = choices.parentElement!;
          const stacked = getComputedStyle(host).flexDirection === "column";
          const a = list.getBoundingClientRect();
          const b = palette.getBoundingClientRect();
          const entries = Array.from(choices.querySelectorAll<HTMLElement>("[data-block-kind]"));
          const before = list.scrollTop;
          entries[0]!.focus();
          entries.at(-1)!.focus();
          const last = entries.at(-1)!.getBoundingClientRect();
          list.scrollLeft = 100;
          const horizontal = list.scrollLeft;
          list.scrollLeft = 0;
          const actions = Array.from(list.querySelectorAll<HTMLElement>('.semio-step-card [data-slot="button-group-item"]'));
          return {
            horizontal, direct: actions.length > 0 && actions.every(el => el.parentElement?.getAttribute("data-slot") === "shared-border-row"),
            actionWidth: Math.min(...actions.map(el => el.getBoundingClientRect().width)),
            stacked, seam: stacked ? b.top - a.bottom : b.left - a.right,
            overflow: [host, list, choices].map(el => el.scrollWidth - el.clientWidth),
            reach: last.bottom <= b.bottom + 1 && last.top >= b.top - 1 && list.scrollTop === before,
            height: Math.min(...Array.from(host.querySelectorAll("button"), button => button.getBoundingClientRect().height)),
          };
        });
        const label = JSON.stringify({ width, height, device, result });
        expect.soft(result.direct, label).toBe(true);
        expect.soft(result.horizontal, label).toBe(0);
        expect.soft(result.actionWidth, label).toBeGreaterThanOrEqual(touch ? viewport.minimumTouch : 32);
        expect.soft(result.seam, label).toBe(viewport.gutter);
        expect.soft(result.stacked, label).toBe(width! <= 390);
        expect.soft(result.overflow, label).toEqual([0, 0, 0]);
        expect.soft(result.reach, label).toBe(true);
        if (touch) expect.soft(result.height, label).toBeGreaterThanOrEqual(viewport.minimumTouch);
      }
      await page.close();
    }
  } finally {
    await browser.close();
  }
});
