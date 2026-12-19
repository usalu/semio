import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
import { audit } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/📐️audit.mjs";
const [vp = "390x844", scheme = "light"] = process.argv.slice(2);
const [w, h] = vp.split("x").map(Number);
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const b = await launch();
const c = await b.newContext({ viewport: { width: w, height: h }, hasTouch: w < 1200, isMobile: w < 768, userAgent: w < 768 ? UA : undefined, locale: "de-DE", colorScheme: scheme });
c.setDefaultTimeout(40000);
const p = await c.newPage();
await p.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded" });
await p.waitForSelector(geometry.intro.callout, { timeout: 90000 });
for (let step = 1; step <= 8; step++) {
  await p.waitForTimeout(1500);
  await p.screenshot({ path: `intro-${vp}-${scheme}-${step}.png` });
  const r = await p.evaluate(audit, geometry);
  console.log("step", step, ["inset", "frame", "track", "gap", "target", "contrast", "scroll"].filter((k) => r[`${k}Count`]).map((k) => `${k} ${r[`${k}Count`]}: ${r[k].slice(0, 2).join(" | ")}`).join("; ") || "clean");
  if (r.contrastCount) console.log(JSON.stringify(await p.evaluate(() => [...document.querySelectorAll('[data-idiom-contrast=fail]')].map((e) => { const s = getComputedStyle(e); return [e.tagName, e.textContent.trim().slice(0, 30), s.color, s.backgroundColor, e.closest('[data-slot]')?.getAttribute('data-slot'), e.className.slice(0, 60), s.opacity]; }))));
  const next = p.locator(geometry.intro.callout).first().locator("button").filter({ hasText: new RegExp(geometry.intro.next) }).first();
  if (!(await next.count())) break;
  await next.click();
}
await b.close();
