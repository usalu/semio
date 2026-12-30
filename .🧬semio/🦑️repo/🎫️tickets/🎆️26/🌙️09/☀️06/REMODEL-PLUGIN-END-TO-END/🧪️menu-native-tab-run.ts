import { chromium, webkit } from "playwright";

const file = Bun.file(new URL("./🗑️generated/menu-native-tab.js", import.meta.url));
const server = Bun.serve({ port: 0, fetch(request) { return new URL(request.url).pathname === "/fixture.js" ? new Response(file, { headers: { "content-type": "text/javascript" } }) : new Response('<div id="root"></div><script type="module" src="/fixture.js"></script>', { headers: { "content-type": "text/html" } }); } });
try {
  for (const [name, engine] of [["chromium", chromium], ["webkit", webkit]] as const) {
    const browser = await engine.launch(name === "chromium" ? { channel: "chrome", headless: true } : { headless: true });
    try {
      const page = await browser.newPage();
      for (const [key, expected] of [["Tab", "after"], ["Shift+Tab", "before"], ["Escape", "owner"]] as const) {
        await page.goto(server.url.href);
        const owner = page.locator("#owner");
        if (key !== "Escape") {
          await owner.focus();
          await page.keyboard.press(key);
          const ordinary = await page.evaluate(() => document.activeElement?.id);
          if (ordinary !== expected) throw Error(`${name} ordinary ${key}: expected ${expected}, focus=${ordinary}`);
        }
        await owner.focus();
        await page.keyboard.press("Enter");
        await page.locator('[role="menu"]').waitFor();
        await page.keyboard.press(key);
        await page.locator('[role="menu"]').waitFor({ state: "detached", timeout: 5000 });
        const actual = await page.evaluate(() => document.activeElement?.id);
        const menu = await page.locator('[role="menu"]').count();
        if (actual !== expected || menu !== 0) throw Error(`${name} ${key}: focus=${actual}, menu=${menu}`);
        console.log(`${name} ${key}: ${actual}`);
      }
    } finally { await browser.close(); }
  }
} finally { server.stop(true); }
