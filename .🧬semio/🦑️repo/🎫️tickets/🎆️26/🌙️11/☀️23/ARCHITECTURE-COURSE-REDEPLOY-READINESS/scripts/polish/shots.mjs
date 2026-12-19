import { chromium, BASE } from "../../ui/lib.mjs";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
const dir = fileURLToPath(new URL("./shots/", import.meta.url));
const [vps, schemes, screens, tag = "s"] = process.argv.slice(2);
mkdirSync(dir, { recursive: true });
const b = await chromium.launch({ channel: "chromium" });
for (const vp of vps.split(",")) {
  const [w, h] = vp.split("x").map(Number);
  for (const scheme of schemes.split(",")) {
    const phone = w < 600;
    const c = await b.newContext({ viewport: { width: w, height: h }, hasTouch: w < 1024, isMobile: phone, locale: "de-DE", colorScheme: scheme });
    await c.addInitScript(() => localStorage.setItem("semio.course.architecture.introduced", "true"));
    const p = await c.newPage();
    await p.goto(BASE, { waitUntil: "domcontentloaded" });
    await p.waitForSelector("#course-main", { timeout: 60000 });
    for (const s of screens.split(",")) {
      await p.evaluate((x) => { location.hash = x; }, s);
      await p.waitForTimeout(2500);
      await p.screenshot({ path: `${dir}${tag}-${vp}-${scheme}-${s || "overview"}.png` });
    }
    await c.close();
  }
}
await b.close();
