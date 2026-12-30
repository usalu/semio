/** 👆 Verifies browser JSPI and native tap delivery independently of the workbook site. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { join } from "node:path";
import { root } from "./xlsx-window-model-harness.ts";

const manifest = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json");
const engine = process.argv[2] ?? "chromium";
assert(engine === "chromium" || engine === "firefox" || engine === "webkit", "choose chromium, firefox, or webkit");
const generated = join(import.meta.dir, "🗑️generated");
mkdirSync(generated, { recursive: true });
const scratch = mkdtempSync(join(realpathSync(generated), "browser-oracle-"));
const playwright = createRequire(manifest)("playwright") as typeof import("playwright");
let browser: import("playwright").Browser | undefined;
let profile: import("playwright").BrowserContext | undefined;
try {
  const device = engine === "chromium" ? playwright.devices["iPhone 13"]! : {};
  if (engine === "firefox") profile = await playwright.firefox.launchPersistentContext(scratch);
  else browser = await playwright[engine].launch();
  const page = profile ? profile.pages()[0] ?? await profile.newPage() : await browser!.newPage(device);
  const resumed = await page.evaluate(async () => {
    const wasm = WebAssembly as typeof WebAssembly & {
      Suspending: new (call: () => Promise<number>) => Function;
      promising: (call: Function) => () => Promise<number>;
    };
    const forwardingModule = new Uint8Array([
      0, 97, 115, 109, 1, 0, 0, 0,
      1, 5, 1, 96, 0, 1, 127,
      2, 7, 1, 1, 116, 1, 105, 0, 0,
      3, 2, 1, 0,
      7, 7, 1, 3, 114, 117, 110, 0, 1,
      10, 6, 1, 4, 0, 16, 0, 11
    ]);
    const result = await wasm.instantiate(forwardingModule, { t: { i: new wasm.Suspending(() => Promise.resolve(42)) } });
    return wasm.promising(result.instance.exports.run as Function)();
  });
  assert.equal(resumed, 42, `${engine} must suspend and resume WebAssembly with ordinary launch options`);
  console.log(`${engine} ${browser?.version() ?? "managed"} suspended and resumed WebAssembly`);
  if (engine === "chromium") {
    await page.setContent('<button type="button">Open worksheet</button>');
    await page.evaluate(() => {
      document.querySelector("button")!.addEventListener("pointerdown", event => {
        document.body.dataset.pointer = event.pointerType;
      });
    });
    assert(await page.evaluate(() => navigator.maxTouchPoints > 0 && screen.width <= 420));
    await page.getByRole("button", { name: "Open worksheet" }).tap();
    assert.equal(await page.locator("body").getAttribute("data-pointer"), "touch");
    console.log(`${engine} touch oracle passed`);
  }
} finally {
  try {
    await profile?.close();
    await browser?.close();
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}
