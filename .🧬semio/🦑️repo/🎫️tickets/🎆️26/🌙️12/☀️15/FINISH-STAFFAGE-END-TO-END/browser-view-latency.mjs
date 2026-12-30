import { chromium } from "playwright";

const root = new URL(process.argv[2] ?? "http://127.0.0.1:18765").origin;
const view = process.argv[3] ?? "dark-line";
const cases = [
  { route: "/humans/person-pushing-bicycle", start: "walk-heel-strike-l", measures: ["parking-raises-wheel", "parking-settles"], style: "realistic" },
  { route: "/components/reclaimed-cast-iron-bathtub", start: "reinstalled", measures: ["footed-key", "filled"], style: "retro" },
];
const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
  for (const { route, start, measures, style } of cases) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: "reduce", locale: "en-US" });
    await page.addInitScript(() => {
      globalThis.mainTasks = [];
      new PerformanceObserver((entries) => {
        globalThis.mainTasks.push(...entries.getEntries().map(({ startTime, duration }) => ({ startTime, duration })));
      }).observe({ type: "longtask", buffered: true });
    });
    const address = (pose) => `#${route}?${new URLSearchParams({ vp: "front", st: style, scale: "50", pose, view })}`;
    const figure = "[data-viewer] [data-stage]:not([data-model]) svg";
    await page.goto(root + "/" + address(start));
    await page.locator(figure).first().waitFor();
    for (const pose of measures) {
      const sample = await page.evaluate(async ({ hash, selector }) => {
        const svg = document.querySelector(selector);
        const start = performance.now();
        const change = new Promise((resolve, reject) => {
          const timer = setTimeout(() => {
            observer.disconnect();
            reject(new Error("No replacement drawing"));
          }, 5000);
          const observer = new MutationObserver(() => {
            if (document.querySelector(selector) === svg) return;
            observer.disconnect();
            clearTimeout(timer);
            requestAnimationFrame(() => resolve(performance.now() - start));
          });
          observer.observe(document.querySelector("[data-viewer]"), { childList: true, subtree: true });
        });
        location.hash = hash;
        const nextFrame = await change;
        await new Promise((resolve) => setTimeout(resolve, 70));
        return { nextFrameMs: Math.round(nextFrame), longTasks: globalThis.mainTasks.filter((task) => task.startTime >= start).map((task) => task.duration) };
      }, { hash: address(pose), selector: figure });
      console.log(JSON.stringify({ route, pose, style, view, ...sample }));
    }
    await page.close();
  }
} finally {
  await browser.close();
}
