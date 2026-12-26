/** 🪂️ Checks that a browser without WebGPU still draws graphs and text: `bun without-webgpu.ts <url> [<screenshot folder>]`. */
import { join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";

const [url, folder] = process.argv.slice(2);
if (!url) throw new Error("without-webgpu.ts <url> [<screenshot folder>]");
const { chromium } = await loadPlaywrightV1(join(import.meta.dirname, "../../../../../../../.."));
const cases = { "no adapter": ["--disable-features=WebGPU,WebGPUService"], "no 3D at all": ["--disable-features=WebGPU,WebGPUService", "--disable-gpu", "--disable-webgl", "--disable-3d-apis"] };
let failed = 0;

for (const [name, args] of Object.entries(cases)) {
  const browser = await chromium.launch({ headless: true, channel: "chromium", args });
  const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-US" });
  const warnings = new Set<string>();
  page.on("console", (message: { type(): string; text(): string }) => ["warning", "error"].includes(message.type()) && warnings.add(message.text().slice(0, 160)));
  await page.goto(`${url}?example=cap-open-ports`);
  await page.getByText(/Finished after/).first().waitFor({ timeout: 60_000 });
  await page.waitForTimeout(2_000);
  const colours: Record<string, number> = await page.evaluate(() => Object.fromEntries([...document.querySelectorAll("canvas")].filter((canvas) => canvas.width > 100 && canvas.height > 100).map((canvas, index) => {
    const copy = document.createElement("canvas");
    [copy.width, copy.height] = [canvas.width, canvas.height];
    const context = copy.getContext("2d")!;
    context.drawImage(canvas, 0, 0);
    const pixels = context.getImageData(0, 0, copy.width, copy.height).data, seen = new Set<number>();
    for (let at = 0; at < pixels.length; at += 4) if (pixels[at + 3]! > 200) seen.add((pixels[at]! << 16) | (pixels[at + 1]! << 8) | pixels[at + 2]!);
    return [`${index}: ${canvas.closest("[data-surface-id],[aria-label]")?.getAttribute("aria-label") ?? canvas.className.slice(0, 40)}`, seen.size];
  })));
  const drawn = Object.values(colours).filter((count) => count > 8).length;
  const ok = drawn >= 4;
  if (!ok) failed++;
  console.log(ok ? "ok  " : "FAIL", name, `${drawn} canvases with a picture`, JSON.stringify(colours), [...warnings].join(" | "));
  if (folder) await page.screenshot({ path: join(folder, `without-webgpu-${name.replaceAll(" ", "-")}.png`) });
  await browser.close();
}
process.exit(failed);
