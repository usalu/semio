/** 📐 Measures toolbar and viewport placement at mobile widths. */
import { chromium } from "playwright";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite, closeStaticSite } = await import(pathToFileURL(host).href);
const browser = await chromium.launch();
try {
  for (const root of process.argv.slice(2)) {
    const { origin, server } = await serveStaticSite(resolve(root));
    try {
      for (const width of [390, 320]) {
        const page = await browser.newPage({ viewport: { width, height: 844 }, isMobile: true, hasTouch: true });
        try {
          await page.goto(origin);
          await page.locator("#language").selectOption("de");
          await page.locator("#sample").click();
          await page.locator("#entity").selectOption("16");
          const measurement = await page.evaluate(() => {
            const rect = selector => {
              const node = document.querySelector(selector);
              if (!node) return null;
              const { y, height, width } = node.getBoundingClientRect();
              const style = getComputedStyle(node);
              return [y, height, width, style.display, style.gridColumn, node.textContent.trim().slice(0, 60)];
            };
            const elements = [".document-toolbar", ".file-actions", "#cancel", "#export", "#export-zip", "#draft-save", "#draft-resume", "#draft-copy", "#draft-status", ".document-status", ".viewport", "#view"];
            const normal = Object.fromEntries(elements.map(selector => [selector, rect(selector)]));
            const copy = document.querySelector("#draft-copy");
            if (copy) copy.hidden = true;
            return { normal, copyHidden: { viewport: rect("#view"), toolbar: rect(".file-actions") } };
          });
          console.log(JSON.stringify({ root, width, ...measurement }));
        } finally { await page.close(); }
      }
    } finally { await closeStaticSite(server); }
  }
} finally { await browser.close(); }
