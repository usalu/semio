import { chromium } from "./journey-kit.ts";

/** 🔬️ Diagnostic driver: launches the headless shell with GPU logging on and reports whether the GPU process comes up. */
const browser = await chromium.launch({ args: ["--enable-logging=stderr", "--v=0", "--vmodule=gpu_init*=2,gpu_process_host*=2"], env: { ...process.env } });
const page = await browser.newPage();
await page.setContent("<p>x</p>");
await Bun.sleep(4000);
console.log("canvas", await Promise.race([page.evaluate(() => { const c = document.createElement("canvas"); c.width = 1; c.height = 1; c.getContext("2d")!.fillRect(0, 0, 1, 1); return "ok"; }), Bun.sleep(6000).then(() => "TIMEOUT")]));
process.exit(0);
