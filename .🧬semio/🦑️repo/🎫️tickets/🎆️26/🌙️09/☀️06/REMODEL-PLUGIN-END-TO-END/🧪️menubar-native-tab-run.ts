import { chromium, webkit } from "playwright";

const file = Bun.file(new URL("./🗑️generated/menubar-fixture/🧪️menubar-native-tab.js", import.meta.url));
const server = Bun.serve({ port: 0, fetch(request) { return new URL(request.url).pathname === "/fixture.js" ? new Response(file, { headers: { "content-type": "text/javascript" } }) : new Response('<div id="root"></div><script type="module" src="/fixture.js"></script>', { headers: { "content-type": "text/html" } }); } });
try {
  for (const [name, engine] of [["chromium", chromium], ["webkit", webkit]] as const) {
    const browser = await engine.launch(name === "chromium" ? { channel: "chrome", headless: true } : { headless: true });
    try {
      const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
      page.setDefaultTimeout(5000);
      page.on("pageerror", error => console.error(`${name} page error: ${error.message}`));
      for (const [key, expected] of [["Tab", "after"], ["Shift+Tab", "before"], ["Escape", "ui.menuBar.edit"]] as const) {
        await page.goto(server.url.href);
        const owner = page.locator('[id="ui.menuBar.edit"]');
        await owner.waitFor();
        if (key !== "Escape") {
          await page.keyboard.press("F10"); await page.keyboard.press("ArrowRight"); await page.keyboard.press(key);
          const ordinary = await page.evaluate(() => document.activeElement?.id);
          if (ordinary !== expected) throw Error(`${name} ordinary ${key}: expected ${expected}, focus=${ordinary}`);
        }
        await page.locator('[id="ui.menuBar.file"]').focus();
        await page.keyboard.press("Enter");
        await page.locator('[role="menu"]').waitFor();
        await page.keyboard.press("ArrowRight");
        await page.keyboard.press(key);
        await page.locator('[role="menu"]').waitFor({ state: "detached", timeout: 5000 });
        const actual = await page.evaluate(() => document.activeElement?.id);
        if (actual !== expected) throw Error(`${name} switched ${key}: expected=${expected} focus=${actual}`);
        console.log(`${name} switched ${key}: ${actual}`);
      }
    } finally { await browser.close(); }
  }
} finally { server.stop(true); }
