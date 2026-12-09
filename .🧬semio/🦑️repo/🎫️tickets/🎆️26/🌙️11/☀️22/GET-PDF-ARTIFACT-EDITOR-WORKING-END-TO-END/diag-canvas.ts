import { chromium } from "./journey-kit.ts";

/** 🔬️ Diagnostic driver: which 2D-canvas operation blocks the page main thread in the headless shell (each variant in a fresh browser)? */
const quick = <T>(promise: Promise<T>) => Promise.race([promise, Bun.sleep(6000).then(() => "TIMEOUT")]);
const variants: Record<string, string> = {
  fillStyleOnly: `const c = document.createElement("canvas"); c.width = 1; c.height = 1; const x = c.getContext("2d"); x.fillStyle = "rgba(0,0,0,0)"; "ok"`,
  fillRectDefault: `const c = document.createElement("canvas"); c.width = 1; c.height = 1; const x = c.getContext("2d"); x.fillRect(0, 0, 1, 1); "ok"`,
  fillRectAttached: `const c = document.createElement("canvas"); c.width = 1; c.height = 1; document.body.append(c); const x = c.getContext("2d"); x.fillRect(0, 0, 1, 1); "ok"`,
  readFrequently: `const c = document.createElement("canvas"); c.width = 1; c.height = 1; const x = c.getContext("2d", { willReadFrequently: true }); x.fillRect(0, 0, 1, 1); "ok"`,
  big: `const c = document.createElement("canvas"); c.width = 300; c.height = 150; const x = c.getContext("2d"); x.fillRect(0, 0, 10, 10); "ok"`,
};
const flags: Record<string, string[]> = { none: [], noAccel2d: ["--disable-accelerated-2d-canvas"], noGpu: ["--disable-gpu"], noGpuNoComp: ["--disable-gpu", "--disable-gpu-compositing"], swangle: ["--use-angle=swiftshader", "--use-gl=angle"], inProcess: ["--in-process-gpu"], noRaster: ["--disable-gpu-rasterization", "--disable-accelerated-2d-canvas", "--disable-gpu"] };
for (const [flag, args] of Object.entries(flags)) {
  const browser = await chromium.launch({ args });
  const page = await browser.newPage();
  await page.setContent("<p>x</p>");
  console.log("R " + flag, await quick(page.evaluate(variants.fillRectDefault!)));
  await Promise.race([browser.close(), Bun.sleep(3000)]);
}
process.exit(0);
