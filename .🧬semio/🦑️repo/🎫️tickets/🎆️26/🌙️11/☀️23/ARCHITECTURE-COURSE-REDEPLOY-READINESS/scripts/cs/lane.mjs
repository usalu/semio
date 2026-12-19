import { launch, played } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
import cases from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🧬️idiom.cases.json" with { type: "json" };
const g = cases.geometry;
const browser = await launch();
const state = await played(browser);
for (const [w, h] of [[390, 844], [1024, 768], [1440, 900]]) for (const screen of ["board", "badges", "learner", "quizzes", "prefs"]) {
  const ctx = await browser.newContext({ storageState: state, viewport: { width: w, height: h }, locale: g.locale, hasTouch: w < 800, isMobile: w < 500 });
  ctx.setDefaultTimeout(120000);
  await ctx.addInitScript(([k]) => localStorage.setItem(k, "true"), [g.introducedKey]);
  const page = await ctx.newPage();
  await page.goto(g.base, { waitUntil: "domcontentloaded" });
  await page.waitForSelector("#course-main");
  await page.evaluate((s) => { location.hash = s; }, screen);
  await page.waitForTimeout(4000);
  const r = await page.evaluate(() => {
    const foot = document.querySelector(".course-app > footer").getBoundingClientRect();
    const vps = [...document.querySelectorAll('#course-main *')].filter((e) => e.scrollHeight > e.clientHeight + 2 && /auto|scroll/.test(getComputedStyle(e).overflowY));
    const out = [];
    for (const e of vps) {
      e.scrollTop = e.scrollHeight;
      const leaves = [...e.querySelectorAll("*")].filter((k) => k.children.length === 0 && k.textContent.trim() && k.getBoundingClientRect().height > 0);
      const bottom = Math.max(...leaves.map((k) => k.getBoundingClientRect().bottom));
      out.push({ cls: e.className.toString().slice(0, 25), lastText: Math.round(bottom), padB: getComputedStyle(e).paddingBottom, lane: Math.round(foot.top - 56) });
    }
    return { footTop: Math.round(foot.top), out };
  });
  console.log(w, screen, JSON.stringify(r));
  await ctx.close();
}
await browser.close();
