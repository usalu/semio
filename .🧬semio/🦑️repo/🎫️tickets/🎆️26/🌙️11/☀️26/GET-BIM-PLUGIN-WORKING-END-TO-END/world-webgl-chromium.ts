import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const load = (file: string) => import(pathToFileURL(resolve(file)).href);
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const { repoPlaywrightBrowsersPath } = await load(repo + "/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
const { browserLaunchOptionsV1, launchBrowserV1 } = await load(repo + "/🧪️testing/🌐️browser/🟦️.ts");
const product = await Bun.build({ entrypoints: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🌤️view-environment/🟦️.ts"], target: "browser", format: "esm" });
assert.ok(product.success, String(product.logs));
const source = await product.outputs[0]!.text();

for (const disabled of [false, true]) {
  const options = browserLaunchOptionsV1();
  const extra = disabled ? ["--disable-webgl"] : [];
  const browser = await launchBrowserV1({ ...options, args: [...options.args, ...extra] });
  try {
    const page = await browser.newPage();
    const result = await page.evaluate(async ({ source, disabled }) => {
      const url = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
      const { worldWebglAvailable, watchWorldContext } = await import(url);
      URL.revokeObjectURL(url);
      const available = worldWebglAvailable();
      if (disabled) return { available };
      const canvas = document.body.appendChild(document.createElement("canvas"));
      const extension = canvas.getContext("webgl2")?.getExtension("WEBGL_lose_context");
      if (!extension) throw new Error("Missing browser WEBGL_lose_context extension");
      const events: Array<[boolean, string, boolean]> = [];
      const stop = watchWorldContext(canvas, (lost: boolean, event: Event) => events.push([lost, event.type, event.defaultPrevented]));
      const awaitEvent = (name: string) => new Promise<void>((complete, fail) => {
        const timer = setTimeout(() => fail(new Error("Timed out waiting for " + name)), 8000);
        canvas.addEventListener(name, () => { clearTimeout(timer); complete(); }, { once: true });
      });
      const lost = awaitEvent("webglcontextlost");
      extension.loseContext();
      await lost;
      await new Promise<void>((complete) => setTimeout(complete, 0));
      const restored = awaitEvent("webglcontextrestored");
      extension.restoreContext();
      await restored;
      stop();
      canvas.dispatchEvent(new Event("webglcontextlost", { cancelable: true }));
      return { available, events };
    }, { source, disabled });
    if (disabled) assert.deepEqual(result, { available: false });
    else assert.deepEqual(result, { available: true, events: [[true, "webglcontextlost", true], [false, "webglcontextrestored", false]] });
    console.log(JSON.stringify({ disabled, ...result }));
  } finally {
    await browser.close();
  }
}
