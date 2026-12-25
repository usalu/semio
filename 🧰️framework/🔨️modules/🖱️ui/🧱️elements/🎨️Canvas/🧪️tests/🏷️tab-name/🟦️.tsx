/** 🏷️ A dock tab keeps its whole name beside its finger-sized controls, measured by the browser on the compiled stylesheet. */
import * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { expect, it } from "vitest";
import { Canvas, Mode, uiDataLabel } from "@semio-tech/ui-react";
import { chromiumProvisioned, launchChromium } from "../../../../🧪️tests/🌐️chromium-launch/🟦️";
import fixture from "../🧫️fixtures/🏷️tab-name/🔣️.json";

it("shows the whole window name on a tablet", async context => {
  const executablePath = process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH;
  if (!executablePath && !(await chromiumProvisioned())) context.skip("Chromium is unavailable");
  const stylesheet = resolve(import.meta.dirname, "../../../../🎨️styling/🖌️ui/🎨️.css");
  const compiler = await compile(await readFile(stylesheet, "utf8"), { base: dirname(stylesheet), onDependency() {} });
  const browser = await launchChromium({ executablePath });
  try {
    const page = await browser.newPage();
    for (const width of fixture.stackWidths)
      for (const name of fixture.names) {
        const windows = ["a", "b"].map(id => ({ id, title: uiDataLabel(name), iconId: "app-window" as const, children: <div /> }));
        const layout = { kind: "stack" as const, activeWindowId: "a", children: [{ kind: "window" as const, windowKindId: "a" }] };
        const markup = renderToStaticMarkup(<Canvas><Mode windows={windows} activeWindowId="a" layout={layout} /></Canvas>);
        const classes = [...markup.matchAll(/class="([^"]*)"/g)].flatMap(match => match[1]!.split(/\s+/));
        await page.setContent(`<style>${compiler.build(classes)} [data-slot="mode-dock-stack"]{height:180px;width:${width}px}</style><div data-ui-device="tablet">${markup}</div>`);
        const label = await page.locator('[data-slot="mode-dock-tab"] [data-slot="inline-label"]').first().evaluate(element => [element.clientWidth, element.scrollWidth]);
        expect(label[0], `${name} in ${width}`).toBeGreaterThan(0);
        expect(label[0], `${name} in ${width}`).toBe(label[1]);
      }
  } finally { await browser.close(); }
}, 60000);
