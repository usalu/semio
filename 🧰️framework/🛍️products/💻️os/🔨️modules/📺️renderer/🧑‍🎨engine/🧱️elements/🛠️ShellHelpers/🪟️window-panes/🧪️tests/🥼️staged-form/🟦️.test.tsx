// @vitest-environment node
import { readFileSync } from "node:fs";
import { dirname } from "node:path";
import { fileURLToPath, URL } from "node:url";
import { compile } from "@tailwindcss/node";
import { Scanner } from "@tailwindcss/oxide";
import { renderToStaticMarkup } from "react-dom/server";
import { ShellScopeProvider, createShellScope } from "@semio-tech/ui-react";
import { createMemoryStoragePort } from "../../../../../../../../../../🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";
import { afterAll, beforeAll, expect, it } from "vitest";
import type { Browser } from "playwright";
import { launchChromium } from "../../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { syncShellLabelLocale, type ResolvedActionDefinition } from "../../../🏷️labels/🟦️.tsx";
import { WindowActionPane } from "../../🟦️.tsx";
import fixture from "./🔣️.json";

const styles = fileURLToPath(new URL("../../../../../../../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css", import.meta.url));
const args = Array.from({ length: fixture.inputs }, (_, i) => ({
  id: `field${i}`, label: `Field ${i + 1}`, schema: { kind: "string" }, required: false,
}));
const action = {
  id: "resize", kind: "view", label: "Resize", category: "geometry", inPalette: true,
  args: [...args, { ...args[0], id: "hidden", label: "Hidden input", presentation: { kind: "hidden" } }],
} as unknown as ResolvedActionDefinition;
const noop = () => undefined;
let browser: Browser;
let stylesheet: Awaited<ReturnType<typeof compile>>;
beforeAll(async () => {
  stylesheet = await compile(readFileSync(styles, "utf8"), { base: dirname(styles), from: styles, onDependency: noop });
  stylesheet.build(new Scanner({ sources: stylesheet.sources }).scan());
  browser = await launchChromium();
}, 120_000);
afterAll(async () => {
  await browser?.close();
  syncShellLabelLocale("en");
});

for (const width of fixture.widths) {
  it(`keeps the staged toolbar attached and the pane singly scrollable at ${width}px`, async () => {
    const page = await browser.newPage({ viewport: { width: width + 24, height: 480 } });
    try {
      for (const locale of ["en", "de"] as const) {
        syncShellLabelLocale(locale);
        const scope = createShellScope({ shellId: "staged-form", storage: createMemoryStoragePort(), initialLocale: locale });
        const markup = renderToStaticMarkup(<ShellScopeProvider scope={scope}><WindowActionPane
          windowId="model" controllerId="editor" actions={[action]} expandedActionId="resize"
          stagedArgsByKey={{}} disabled={false}
          onExpandedChange={noop} onStageArg={noop} onResetArgs={noop} onExecute={noop}
        /></ShellScopeProvider>);
        const classes = ["semio-scope", ...[...markup.matchAll(/class="([^"]*)"/gu)].flatMap((match) => match[1]!.split(/\s+/u))];
        await page.setContent(`<style>${stylesheet.build(classes.filter(Boolean))}</style><main class="semio-scope" style="display:flex;width:${width}px;height:${fixture.bodyHeight}px">${markup}</main>`);
        const pane = page.locator('[data-slot="window-action-pane"]');
        const toolbar = pane.locator('[data-slot="tree-header-actions"]');
        const execute = toolbar.getByRole("button", { name: fixture.labels[locale].execute });
        const reset = toolbar.getByRole("button", { name: fixture.labels[locale].reset });
        const first = (await execute.boundingBox())!;
        const second = (await reset.boundingBox())!;
        expect(Math.abs(first.x + first.width - second.x)).toBeLessThan(0.75);
        expect(Math.abs(first.y - second.y)).toBeLessThan(0.75);
        expect(await toolbar.evaluate((group) => [...group.querySelectorAll("button")].every((button) => {
          const { left, top, width, height } = button.getBoundingClientRect();
          return button.contains(document.elementFromPoint(left + width / 2, top + height / 2));
        }))).toBe(true);
        expect(await pane.locator("input").count()).toBe(fixture.inputs);
        expect(await pane.locator('[aria-expanded="true"]').count()).toBeGreaterThan(0);
        const scroll = await pane.evaluate((owner) => {
          const descendants = [...owner.querySelectorAll("*")].filter((node) =>
            /^(auto|scroll)$/.test(getComputedStyle(node).overflowY) && node.scrollHeight > node.clientHeight);
          const scroller = descendants[0];
          if (scroller) scroller.scrollTop = scroller.scrollHeight;
          return {
            scrollRegions: descendants.length + Number(/^(auto|scroll)$/.test(getComputedStyle(owner).overflowY) && owner.scrollHeight > owner.clientHeight),
            moved: (scroller?.scrollTop ?? 0) > 0,
            overflowX: owner.scrollWidth - owner.clientWidth,
          };
        });
        expect(scroll).toEqual({ scrollRegions: 1, moved: true, overflowX: 0 });
      }
    } finally {
      await page.close();
    }
  }, 30_000);
}
