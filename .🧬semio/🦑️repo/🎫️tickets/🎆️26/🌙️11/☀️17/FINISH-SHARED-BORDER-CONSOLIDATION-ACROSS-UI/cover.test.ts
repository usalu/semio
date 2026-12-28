import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, dirname } from "node:path";
import { readFileSync } from "node:fs";
import { compile } from "@tailwindcss/node";
import layouts from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🧪️tests/layouts.json" with { type: "json" };

test("covered editors retain their own focus and scroll at every size", async () => {
  const theme = "🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css";
  const compiler = await compile(readFileSync(theme, "utf8"), { base: dirname(join(process.cwd(), theme)), onDependency: () => {} });
  const built = await Bun.build({ entrypoints: [join(import.meta.dir, "cover.tsx")], target: "browser", plugins: [{ name: "urls", setup(build) { build.onResolve({ filter: /\?url$/u }, (found) => ({ path: found.path, namespace: "url" })); build.onLoad({ filter: /.*/u, namespace: "url" }, () => ({ contents: "export default '';", loader: "js" })); } }], define: { "process.env.NODE_ENV": '"production"' } });
  if (!built.success) throw new AggregateError(built.logs, "harness does not bundle");
  const script = await built.outputs[0]!.text();
  const browser = await chromium.launch({ headless: true, ...process.env.SEMIO_TEST_BROWSER_CHANNEL ? { channel: process.env.SEMIO_TEST_BROWSER_CHANNEL } : {} });

  try {
    for (const {width,height,locale,touch} of layouts) {
      const page = await browser.newPage({ viewport: {width:width+96,height}, hasTouch:touch });
      const errors:string[] = [];
      page.on("pageerror", e => errors.push(e.message));
      page.setDefaultTimeout(10000);
      await page.route("https://shells.test/**", route => route.fulfill(route.request().url().endsWith("page.js")
        ? {contentType:"text/javascript", body:script}
        : {contentType:"text/html", body:`<!doctype html><html lang="${locale}"><body style="margin:0"><main style="display:grid;grid-template-columns:${width}px 96px;height:${height}px"></main><script type=module src="/page.js"></script></body></html>`}));
      await page.goto("https://shells.test/");
      await page.locator("#open").click();
      const cover = page.locator("[data-semio-document-switch]");
      await cover.waitFor();
      const classes = await page.locator("[class]").evaluateAll(nodes => nodes.flatMap(el => [...el.classList]));
      await page.addStyleTag({content:compiler.build(classes)});
      await page.waitForFunction(() => document.querySelector("[role=status]")?.textContent?.includes("ZZ"));
      const button=cover.locator("button");
      expect(await button.evaluate(el => el === document.activeElement)).toBe(true);
      expect(await cover.evaluate(el => el.scrollWidth === el.clientWidth)).toBe(true);
      if (width < 400) expect(await button.evaluate(el => el.previousElementSibling!.clientHeight < el.previousElementSibling!.scrollHeight)).toBe(true);
      const geometry = await button.evaluate(el => {
        const rect=el.getBoundingClientRect();
        return [rect.height,rect.top-el.previousElementSibling!.getBoundingClientRect().bottom,rect.bottom];
      });
      expect(geometry[0]).toBeGreaterThanOrEqual(touch ? 44 : 24);
      expect(Math.abs(geometry[1]!)).toBeLessThan(0.5);
      expect(geometry[2]!).toBeLessThanOrEqual(height);
      await page.locator("#other").focus();
      await page.keyboard.press("Escape");
      expect(await cover.isVisible()).toBe(true);
      await button.focus();
      await page.keyboard.press("Escape");
      await cover.waitFor({state:"detached"});
      expect(await page.locator("#open").evaluate(el => el === document.activeElement)).toBe(true);
      expect(errors).toEqual([]);
      await page.close();
    }
  } finally { await browser.close(); }
},120000);
