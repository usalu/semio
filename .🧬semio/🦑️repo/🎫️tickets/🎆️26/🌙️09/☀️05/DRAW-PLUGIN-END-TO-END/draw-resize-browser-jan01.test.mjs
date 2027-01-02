/** 📐️ Drives real ResizeObserver notifications through the bundled Window. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { chromium, webkit } from "playwright";

const bundle = await readFile(process.argv[2], "utf8");

for (const engine of [chromium, webkit]) test(`${engine.name()} measures Window chrome outside resize delivery`, { timeout: 15000 }, async () => {
  const browser = await engine.launch({ timeout: 10000, ...(engine === chromium ? { channel: "chrome" } : {}) });
  try {
    const page = await browser.newPage();
    await page.setContent('<style>[data-slot=window-body] { width:var(--body-width); height:400px }</style><div id="mount" style="--body-width:500px"></div>');
    const measured = await page.evaluate(async (source) => {
      const deliveries = [];
      const reads = [];
      const faults = [];
      const listener = (error) => faults.push(error.message);
      addEventListener("error", listener);
      let observing = false;
      const Native = ResizeObserver;
      window.ResizeObserver = new Proxy(Native, {
        construct(target, [callback]) {
          return new target((entries, observer) => {
            if (entries.some(({ target }) => target.getAttribute("data-slot") === "window-body")) deliveries.push(performance.now());
            observing = true;
            try { callback(entries, observer); }
            finally { observing = false; }
          });
        },
      });
      const rect = Element.prototype.getBoundingClientRect;
      Element.prototype.getBoundingClientRect = function() {
        const box = rect.call(this);
        if (this.getAttribute("data-slot") === "window-body") reads.push({ width: box.width, observing });
        return box;
      };
      const moduleUrl = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
      const { mountDrawResize } = await import(moduleUrl);
      URL.revokeObjectURL(moduleUrl);
      const root = document.querySelector("#mount");
      mountDrawResize(root);
      const settle = async () => {
        for (let frame = 0; frame < 5; frame++) await new Promise(resolve => requestAnimationFrame(resolve));
      };
      await settle();
      root.style.setProperty("--body-width", "380px");
      await settle();
      root.style.setProperty("--body-width", "460px");
      await settle();
      return { deliveries: deliveries.length, reads, faults };
    }, bundle);
    assert(measured.deliveries >= 3, "Initial width and both desktop resizes must reach ResizeObserver");
    assert([500, 380, 460].every(width => measured.reads.some(read => read.width === width)), "All three widths must be measured");
    assert.deepEqual(measured.reads.filter(read => read.observing), []);
    assert.deepEqual(measured.faults, []);
  } finally { await browser.close(); }
});
