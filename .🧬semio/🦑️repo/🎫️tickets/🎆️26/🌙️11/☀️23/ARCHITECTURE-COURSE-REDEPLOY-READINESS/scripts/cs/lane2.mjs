import { launch, played } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
import cases from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🧬️idiom.cases.json" with { type: "json" };
const g = cases.geometry;
const browser = await launch();
const state = await played(browser);
const [w, h, screen] = [Number(process.argv[2]), Number(process.argv[3]), process.argv[4]];
const ctx = await browser.newContext({ storageState: state, viewport: { width: w, height: h }, locale: g.locale });
ctx.setDefaultTimeout(120000);
await ctx.addInitScript(([k]) => localStorage.setItem(k, "true"), [g.introducedKey]);
const page = await ctx.newPage();
await page.goto(g.base, { waitUntil: "domcontentloaded" });
await page.waitForSelector("#course-main");
await page.evaluate((s) => { location.hash = s; }, screen);
await page.waitForTimeout(6000);
console.log(await page.evaluate(() => { const m = document.querySelector("#course-main"); return `inline: ${m.getAttribute("style")} | parent ${m.parentElement.className.slice(0,60)} ${m.parentElement.getAttribute("style")} | app ${document.querySelector(".course-app").getAttribute("style")} h=${document.querySelector(".course-app").getBoundingClientRect().height}`; }));
console.log((await page.evaluate(() => {
  let e = [...document.querySelectorAll("#course-main *")].find((x) => getComputedStyle(x).overflowY === "auto" && x.scrollHeight > x.clientHeight + 2); const chain = [];
  for (; e && !e.classList.contains("course-app"); e = e.parentElement) { const c = getComputedStyle(e); chain.push(`${e.tagName}#${e.id}.${e.className.toString().slice(0, 50)} h=${Math.round(e.getBoundingClientRect().height)} disp=${c.display} ov=${c.overflowY} minH=${c.minHeight} hh=${c.height}`); }
  return chain.join("\n");
})));
console.log(JSON.stringify(await page.evaluate(() => {
  const doc = document.scrollingElement; const foot = document.querySelector(".course-app > footer").getBoundingClientRect();
  const over = [...document.querySelectorAll("#course-main, #course-main *")].filter((e) => e.scrollHeight > e.clientHeight + 2).slice(0, 8).map((e) => `${e.tagName}.${e.className.toString().slice(0, 30)} oy=${getComputedStyle(e).overflowY} ${e.clientHeight}/${e.scrollHeight} pb=${getComputedStyle(e).paddingBottom}`);
  return { doc: [doc.clientHeight, doc.scrollHeight], footTop: foot.top, over };
}), null, 1));
await page.evaluate(() => { for (const e of document.querySelectorAll("#course-main *")) if (/auto|scroll/.test(getComputedStyle(e).overflowY) && e.scrollHeight > e.clientHeight + 2) e.scrollTop = e.scrollHeight; });
console.log(await page.evaluate(() => [...document.querySelectorAll(".course-page-frame,.course-page-scroll,.course-home-grid")].map((e) => `${e.className.toString().slice(0,40)} pb=${getComputedStyle(e).paddingBottom} h=${Math.round(e.getBoundingClientRect().height)} bottom=${Math.round(e.getBoundingClientRect().bottom)}`).join("\n")));
await page.waitForTimeout(800);
await page.screenshot({ path: `lane-${w}-${screen}.png` });
await browser.close();
