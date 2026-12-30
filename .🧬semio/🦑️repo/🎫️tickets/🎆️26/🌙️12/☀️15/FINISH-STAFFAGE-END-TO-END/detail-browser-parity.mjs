/** 🧪 Compare release detail SVGs and interaction responsiveness against a baseline server. */
import assert from "node:assert/strict";
import { chromium } from "playwright";

const [baseline = "http://127.0.0.1:18765", candidate = baseline] = process.argv.slice(2);
const cases = [
  { route: "/humans/person-pushing-bicycle", style: "realistic", poses: ["walk-heel-strike-l", "parking-raises-wheel", "parking-settles"] },
  { route: "/components/reclaimed-cast-iron-bathtub", style: "retro", poses: ["reinstalled", "footed-key", "filled"] },
];
const selector = "[data-viewer] [data-stage]:not([data-model]) [data-staffage-figure] svg";
const hash = (item, pose, view) => `#${item.route}?${new URLSearchParams({ vp: "front", st: item.style, scale: "50", pose, view })}`;
const browser = await chromium.launch({ channel: "chrome", headless: true });
const errors = [];
async function open(origin, item, pose, view) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: "reduce", locale: "en-US" });
  page.on("pageerror", error => errors.push(error.message));
  await page.addInitScript(() => {
    globalThis.tasks = [];
    new PerformanceObserver(list => globalThis.tasks.push(...list.getEntries().map(({startTime, duration}) => ({startTime, duration})))).observe({type: "longtask", buffered: true});
  });
  await page.goto(new URL("/" + hash(item, pose, view), origin).href);
  await page.locator(selector).first().waitFor({ timeout: 30000 });
  await page.waitForTimeout(1200);
  return page;
}
async function snapshot(page) {
  return page.locator(selector).first().evaluate(svg => ({
    svg: svg.outerHTML,
    inspection: [...svg.querySelectorAll("[data-part], [data-element], [data-id], [aria-label], title")].map(node => node.outerHTML),
  }));
}
async function switchTo(page, hashes, expected) {
  return page.evaluate(async ({ hashes, expected, selector }) => {
    const start = performance.now();
    const frames = [];
    let last = start, active = true;
    function frame(now) { frames.push(now - last); last = now; if (active) requestAnimationFrame(frame); }
    requestAnimationFrame(frame);
    for (const hash of hashes) { location.hash = hash; await new Promise(resolve => setTimeout(resolve, 20)); }
    let matched = false;
    while (performance.now() - start < 30000) {
      if (document.querySelector(selector)?.outerHTML === expected) { matched = true; break; }
      await new Promise(resolve => setTimeout(resolve, 25));
    }
    await new Promise(resolve => setTimeout(resolve, 500));
    active = false;
    return { matched, finalMatches: document.querySelector(selector)?.outerHTML === expected, elapsedMs: Math.round(performance.now()-start-500), maxFrameGapMs: Math.round(Math.max(0,...frames)), longTasks: globalThis.tasks.filter(task => task.startTime >= start).map(task => Math.round(task.duration)) };
  }, { hashes, expected, selector });
}
try {
  for (const item of cases) for (const view of ["dark-line", "light-solid"]) {
    const expected = [];
    for (const pose of item.poses) {
      const page = await open(baseline, item, pose, view);
      expected.push(await snapshot(page));
      await page.close();
    }
    const page = await open(candidate, item, item.poses[0], view);
    assert.deepEqual(await snapshot(page), expected[0], `${item.route} ${view} initial SVG/inspection differs`);
    for (let index = 1; index < item.poses.length; index++) {
      const result = await switchTo(page, [hash(item, item.poses[index], view)], expected[index].svg);
      console.log(JSON.stringify({ route: item.route, view, pose: item.poses[index], ...result }));
      assert.ok(result.matched && result.finalMatches, `${item.route} ${view} ${item.poses[index]} differs or was overwritten`);
      assert.deepEqual(await snapshot(page), expected[index]);
    }
    await page.close();
    const rapidPage = await open(candidate, item, item.poses[0], view);
    const rapid = await switchTo(rapidPage, [hash(item,item.poses[1],view),hash(item,item.poses[2],view),hash(item,item.poses[0],view),hash(item,item.poses[1],view)], expected[1].svg);
    console.log(JSON.stringify({route:item.route, view, pose:"rapid-final-"+item.poses[1], ...rapid}));
    assert.ok(rapid.matched && rapid.finalMatches, `${item.route} ${view} rapid changes did not retain the last pose`);
    assert.deepEqual(await snapshot(rapidPage), expected[1]);
    await rapidPage.close();
  }
  assert.deepEqual(errors, []);
  console.log("Exact SVG and inspection parity passed.");
} finally { await browser.close(); }
