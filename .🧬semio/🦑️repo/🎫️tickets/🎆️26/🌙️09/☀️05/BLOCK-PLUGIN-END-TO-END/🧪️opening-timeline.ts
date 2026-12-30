import { mkdir, writeFile } from "node:fs/promises";
import { loadavg } from "node:os";
import { join } from "node:path";
import { chromium } from "playwright";

const origin = new URL(process.argv[2] ?? "http://localhost:6310/");
const label = process.argv[3] ?? "before";
const runs = Number(process.argv[4] ?? 3);
const routes = (process.argv[5] ?? "block3d,block5d").split(",");
const sizes = (process.argv[6] ?? "desktop,mobile").split(",");
const out = join(import.meta.dirname, "🗑️generated", "renderer-opening");
await mkdir(out, { recursive: true });

const environments = {
  desktop: { viewport: { width: 1440, height: 900 }, colorScheme: "dark" as const, locale: "en-US" },
  narrow: { viewport: { width: 1024, height: 768 }, colorScheme: "dark" as const, locale: "en-US" },
  light: { viewport: { width: 1440, height: 900 }, colorScheme: "light" as const, locale: "en-US" },
  mobile: { viewport: { width: 375, height: 812 }, colorScheme: "dark" as const, locale: "de-DE", isMobile: true, hasTouch: true },
};

const probe = () => {
  const marks: Record<string, number> = {};
  const long: [number, number][] = [];
  const idle: [number, number][] = [];
  Object.assign(window, { __marks: marks, __long: long, __idle: idle });
  const mark = (name: string) => { marks[name] ??= Math.round(performance.now()); };
  new PerformanceObserver(list => { for (const entry of list.getEntries()) long.push([Math.round(entry.startTime), Math.round(entry.duration)]); }).observe({ type: "longtask", buffered: true });
  const scan = () => {
    if (document.querySelector('[data-slot="navbar"], nav, header')) mark("shell");
    if (document.querySelector("[data-semio-os-ready]")) mark("pluginReady");
    if (document.querySelector("[data-surface-id] canvas")) mark("canvas");
    if (Array.from(document.querySelectorAll('[role="progressbar"]')).some(node => node.closest('[data-surface-id*="world"]'))) mark("meshProgress");
  };
  new MutationObserver(scan).observe(document, { subtree: true, childList: true, attributes: true });
  for (const type of [HTMLCanvasElement.prototype]) {
    const get = type.getContext;
    type.getContext = function (this: HTMLCanvasElement, ...args: unknown[]) {
      const context = (get as (...values: unknown[]) => unknown).apply(this, args) as WebGL2RenderingContext | null;
      if (context && String(args[0]).startsWith("webgl") && !(context as unknown as { __wrapped?: boolean }).__wrapped) {
        (context as unknown as { __wrapped: boolean }).__wrapped = true;
        for (const name of ["drawElements", "drawElementsInstanced"] as const) {
          const draw = context[name].bind(context) as (...values: unknown[]) => void;
          (context as unknown as Record<string, unknown>)[name] = (...values: number[]) => {
            mark("firstDraw");
            if (values[1]! > 600) mark("meshDraw");
            draw(...values);
          };
        }
      }
      return context;
    } as never;
  }
};

const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-gpu"] });
const results: object[] = [];
try {
  for (const size of sizes) {
    for (const route of routes) {
      for (let run = 0; run < runs; run += 1) {
        const context = await browser.newContext(environments[size as keyof typeof environments]);
        const page = await context.newPage();
        await page.addInitScript(probe);
        for (const temperature of ["cold", "warm"]) {
          const errors: string[] = [];
          const requests: [string, number][] = [];
          let start = 0;
          const onConsole = (message: import("playwright").ConsoleMessage) => { if (message.type() === "error") errors.push(`${message.text().slice(0, 300)} @ ${message.location().url}:${message.location().lineNumber}`); };
          const onError = (error: Error) => errors.push(`pageerror ${error.message.slice(0, 300)}`);
          const onRequest = (request: import("playwright").Request) => {
            const path = new URL(request.url()).pathname;
            if (request.isNavigationRequest()) start = Date.now();
            if (/\.glb$|wasm|semio-update-worker|packed/u.test(path)) requests.push([`${decodeURIComponent(path)} ${request.serviceWorker() ? "(sw)" : request.resourceType()}`, Date.now() - start]);
          };
          page.on("console", onConsole);
          page.on("pageerror", onError);
          context.on("request", onRequest);
          const load = loadavg()[0]!;
          if (temperature === "cold") await page.goto(new URL(`${route}/`, origin).href);
          else await page.reload();
          await page.waitForFunction(() => (window as unknown as { __marks?: Record<string, number> }).__marks?.meshDraw, null, { timeout: 60_000 }).catch(() => {});
          await page.waitForTimeout(1500);
          const marks = await page.evaluate(() => (window as unknown as { __marks: Record<string, number> }).__marks);
          const long = await page.evaluate(() => (window as unknown as { __long: [number, number][] }).__long);
          const mesh = await page.evaluate(() => performance.getEntriesByType("resource").filter(entry => entry.name.endsWith(".glb")).map(entry => [Math.round(entry.startTime), Math.round((entry as PerformanceResourceTiming).responseEnd)]));
          if (run === 0 && temperature === "warm") await page.screenshot({ path: join(out, `${label}-${route}-${size}.png`) });
          const result = { size, route, temperature, run, load, marks, meshRequest: mesh[0]?.[0] ?? null, meshResponse: mesh[0]?.[1] ?? null, longTotal: long.reduce((sum, task) => sum + task[1], 0), long, requests, errors };
          results.push(result);
          console.log(JSON.stringify({ size, route, temperature, load: load.toFixed(1), ...marks, meshRequest: result.meshRequest, longTotal: result.longTotal, errors: errors.length }));
          page.off("console", onConsole);
          page.off("pageerror", onError);
          context.off("request", onRequest);
        }
        await context.close();
      }
    }
  }
} finally {
  await browser.close();
  await writeFile(join(out, `${label}-timeline.json`), JSON.stringify(results, null, 1));
}
