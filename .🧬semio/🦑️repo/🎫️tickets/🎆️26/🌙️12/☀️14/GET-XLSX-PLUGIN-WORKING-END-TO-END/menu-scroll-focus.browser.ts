/** 🧭 Checks the menu focus reveal against real browser layout and its neutral vectors. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { launchManagedBrowser } from "./xlsx-managed-browser.ts";
import vectors from "./menu-scroll-target-vectors.json";

process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(process.cwd());
const osPackage = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json");
const browsers = createRequire(osPackage)("playwright") as typeof import("playwright");
const bundle = await Bun.build({
  entrypoints: ["🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.ts"],
  target: "browser",
  format: "esm",
});
assert(bundle.success && bundle.outputs.length === 1, bundle.logs.join("\n"));
const source = await bundle.outputs[0].text();

for (const engine of ["chromium", "firefox", "webkit"] as const) {
  const browser = await launchManagedBrowser(browsers[engine], { timeout: 20_000 });
  try {
    const page = await browser.newPage();
    const actual = await page.evaluate(async ({ source, vectors }) => {
      const url = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
      try {
        const { revealScrollFocus } = await import(url);
        return vectors.map(({ inside, initial, start, end, target }) => {
          document.body.innerHTML = '<div id="view"><div id="content"></div></div><button id="outside">Outside</button>';
          const view = document.querySelector<HTMLElement>("#view")!;
          const content = document.querySelector<HTMLElement>("#content")!;
          const outside = document.querySelector<HTMLButtonElement>("#outside")!;
          view.style.cssText = "width:100px;height:100px;overflow:auto";
          content.style.cssText = "position:relative;height:300px";
          const row = document.createElement("button");
          row.style.cssText = `position:absolute;top:${initial + start}px;height:${end - start}px;width:20px`;
          (inside ? content : document.body).append(row);
          view.scrollTop = initial;
          if (target === "active") {
            row.focus({ preventScroll: true });
            revealScrollFocus(view);
          } else {
            outside.focus({ preventScroll: true });
            revealScrollFocus(view, row);
          }
          return view.scrollTop;
        });
      } finally {
        URL.revokeObjectURL(url);
      }
    }, { source, vectors });
    assert.deepEqual(actual, vectors.map(vector => vector.expected), engine);
    console.log(`${engine} ${browser.version()} passed ${actual.length} real layout cases`);
  } finally {
    await browser.close();
  }
}
