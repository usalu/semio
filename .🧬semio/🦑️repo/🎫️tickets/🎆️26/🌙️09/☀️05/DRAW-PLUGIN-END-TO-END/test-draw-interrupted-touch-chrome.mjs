import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";

const [journeyRoot, production] = process.argv.slice(2);
const { verifyInterruptedTouchMenuV1 } = await import(pathToFileURL(resolve(journeyRoot, "🫳️touch-menu.mjs")));
const { interruptedMenu } = JSON.parse(await readFile(resolve(journeyRoot, "🫳️touch-plan.json"), "utf8"));
const sourcePath = resolve(production);
const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 430, height: 932 }, hasTouch: true });
  for (const before of [true, false]) {
    const source = await readFile(sourcePath, "utf8");
    const previous = source
      .replace('  view?.addEventListener("blur", reset);\n', "")
      .replace('  document.addEventListener("visibilitychange", visibility);\n', "");
    assert.notEqual(previous, source);
    const build = await Bun.build({
      entrypoints: [sourcePath], target: "browser", format: "esm",
      plugins: [{
        name: "production-source",
        setup(build) {
          build.onLoad({ filter: /👆️long-press\/🟦️\.ts$/u }, ({ path }) => path === sourcePath
            ? { contents: before ? previous : source, loader: "ts" }
            : undefined);
        },
      }],
    });
    assert(build.success, build.logs.join("\n"));
    const output = await build.outputs[0].text();
    await page.setContent('<div data-shell-id="one"><section data-slot="window"><div id="host" data-surface-id="scene"><canvas width="400" height="600"></canvas></div></section></div>');
    await page.evaluate(async (source) => {
      const url = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
      try {
        const { attachTouchContextMenuV1 } = await import(url);
        window.cleanupPress = attachTouchContextMenuV1(document.getElementById("host"), { holdMs: 500, slopPx: 10 });
      } finally { URL.revokeObjectURL(url); }
    }, output);
    try {
      if (before) {
        const red = { ...interruptedMenu, expected: { afterBlur: 1, afterNext: 1 } };
        assert.deepEqual(await verifyInterruptedTouchMenuV1(page.locator("canvas"), red), red.expected);
      } else {
        const result = await verifyInterruptedTouchMenuV1(page.locator("canvas"), interruptedMenu);
        console.log("Chromium verified retired and follow-up long presses", JSON.stringify(result));
      }
    } finally { await page.evaluate(() => window.cleanupPress()); }
  }
} finally { await browser.close(); }
