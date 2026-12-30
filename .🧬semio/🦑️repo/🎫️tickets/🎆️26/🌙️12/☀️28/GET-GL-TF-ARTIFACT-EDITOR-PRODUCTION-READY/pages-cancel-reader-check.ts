import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { fixtureGlb } from "./glb-fixture.mjs";
import { verifyDroppedFileReadCancellation } from "./pages-cancel-read.ts";

const reader = resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts");
const bundle = await Bun.build({
  entrypoints: [reader],
  target: "browser",
  plugins: [{
    name: "unrelated-download-boundaries",
    setup(builder) {
      builder.onResolve({ filter: /^(?:@semio-tech\/framework(?:-actor\/wire-turn)?|\.\.\/\.\.\/\.\.\/📤️SegmentedDownload\/🟦️\.ts)$/ }, args => ({
        path: args.path,
        namespace: "reader-oracle",
      }));
      builder.onLoad({ filter: /.*/, namespace: "reader-oracle" }, () => ({
        contents: `const unexpected = () => { throw new Error("Unrelated download boundary"); };
          export const MEDIA_EXPORT_BASE64_ENCODING = "base64";
          export class MediaExportEncodingError extends Error {}
          export const mediaExportBytes = unexpected;
          export const wireMediaExportEncoding = unexpected;
          export const segmentedDownloadSinkFactory = () => unexpected;`,
      }));
    },
  }],
});
assert.ok(bundle.success, bundle.logs.join("\n"));
const readerScript = await bundle.outputs[0]!.text();
const browser = await chromium.launch({
  headless: true,
  channel: existsSync(chromium.executablePath()) ? undefined : "chrome",
});
try {
  const page = await browser.newPage();
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", event => { if (event.type() === "error") errors.push(event.text()); });
  page.on("requestfailed", request => errors.push(request.url() + " " + request.failure()?.errorText));
  const html = `<!doctype html><meta charset="utf-8"><div class="semio-world-3d-host"><canvas></canvas></div>
    <button id="open-old">Open first model</button><button id="open-new">Open second model</button>
    <script type="module">
      import { readSelectedFilesBoundedV1, requestFileSelectionV1 } from "/reader.js";
      const originalClick = HTMLInputElement.prototype.click;
      const inputs = [];
      HTMLInputElement.prototype.click = function () {
        inputs.push(this);
        originalClick.call(this);
      };
      const selection = new AbortController();
      window.retirePreviousChooser = () => selection.abort();
      window.previousChooserDetached = () => inputs[0].onchange === null && inputs[0].oncancel === null && !inputs[0].isConnected;
      document.querySelector("#open-old").onclick = () => {
        window.previousSelection = requestFileSelectionV1(".glb", true, selection.signal);
      };
      let activeRead;
      document.querySelector("#open-new").onclick = () => {
        activeRead?.abort();
        window.nextSelection = requestFileSelectionV1(".glb");
      };
      const nativeRead = FileReader.prototype.readAsArrayBuffer;
      window.readerNativeRestored = () => FileReader.prototype.readAsArrayBuffer === nativeRead;
      window.readChosen = async () => readSelectedFilesBoundedV1(await window.nextSelection, "dataUrl", 4_000_000, { signal: new AbortController().signal, progress() {} });
      window.readRemaining = async (input) => {
        const bytes = Uint8Array.from(atob(input), value => value.charCodeAt(0));
        const file = new File([bytes], "recovery.glb", { type: "model/gltf-binary" });
        return await readSelectedFilesBoundedV1([file], "dataUrl", 4_000_000, {
          signal: new AbortController().signal,
          progress() {},
        });
      };
      window.compareModelEncoding = async () => {
        const prototype = Uint8Array.prototype;
        const method = Object.getOwnPropertyDescriptor(prototype, "toBase64");
        if (typeof method?.value !== "function") return null;
        const bytes = new Uint8Array(12 * 1024 * 1024 + 5);
        for (let i = 0; i < bytes.length; i++) bytes[i] = (i * 13 + 251) & 255;
        bytes.set([103, 108, 84, 70]);
        const file = new File([bytes], "benchmark.glb", { type: "model/gltf-binary" });
        const measure = async (enable) => {
          Object.defineProperty(prototype, "toBase64", { ...method, value: enable ? method.value : undefined });
          let start;
          const [model] = await readSelectedFilesBoundedV1([file], "dataUrl", 16 * 1024 * 1024, {
            signal: new AbortController().signal,
            progress() {},
            preparation: phase => {
              if (phase.phase === "encoding" && phase.completed === 0) start = performance.now();
            },
          });
          return { data: model.contents, elapsed: performance.now() - start };
        };
        const native = [], fallback = [];
        try {
          for (let i = 0; i < 5; i++) {
            const first = await measure(i % 2 === 0);
            const second = await measure(i % 2 !== 0);
            if (first.data !== second.data) throw new Error("The encoders disagree");
            if (i > 0) {
              native.push((i % 2 === 0 ? first : second).elapsed);
              fallback.push((i % 2 === 0 ? second : first).elapsed);
            }
          }
        } finally { Object.defineProperty(prototype, "toBase64", method); }
        return { bytes: bytes.length, native, fallback };
      };
      document.querySelector("canvas").addEventListener("drop", event => {
        event.preventDefault();
        const files = Array.from(event.dataTransfer.files);
        const controller = new AbortController();
        activeRead = controller;
        const band = document.createElement("section");
        band.setAttribute("data-semio-file-intake-band", "");
        band.setAttribute("role", "status");
        const progress = document.createElement("progress");
        const button = document.createElement("button");
        button.textContent = "Cancel";
        button.addEventListener("click", () => controller.abort());
        band.append(files[0].name, progress, button);
        document.body.append(band);
        readSelectedFilesBoundedV1(files, "dataUrl", 4_000_000, {
          signal: controller.signal,
          progress(completed, total) {
            progress.max = total;
            progress.value = completed;
          },
        }).then(() => { throw new Error("Cancelled bytes resolved"); }, error => {
          if (error !== controller.signal.reason) throw error;
          window.readerAborted = true;
        }).finally(() => band.remove());
      });
      window.readerReady = true;
    </script>`;
  await page.route("https://intake-test.invalid/**", async route => {
    const script = new URL(route.request().url()).pathname === "/reader.js";
    await route.fulfill({ contentType: script ? "text/javascript" : "text/html", body: script ? readerScript : html });
  });
  await page.goto("https://intake-test.invalid/");
  type BrowserState = {
    readerReady: boolean;
    readerAborted: boolean;
    readerNativeRestored(): boolean;
    retirePreviousChooser(): void;
    previousChooserDetached(): boolean;
    previousSelection: Promise<File[]>;
    nextSelection: Promise<File[]>;
    readRemaining(input: string): Promise<{ name: string; contents: string }[]>;
    readChosen(): Promise<{ name: string; contents: string }[]>;
    compareModelEncoding(): Promise<{ bytes: number; native: number[]; fallback: number[] } | null>;
  };
  await page.waitForFunction(() => (globalThis as { readerReady?: boolean }).readerReady, undefined, { timeout: 5_000 })
    .catch(error => { throw new Error(errors.join("\n") || "Reader did not initialize", { cause: error }); });
  const bytes = Buffer.alloc(3 * 256 * 1024);
  const held = fixtureGlb({ asset: { version: "2.0" }, buffers: [{ byteLength: bytes.length }] }, bytes);
  const progress = await verifyDroppedFileReadCancellation(page, held);
  assert.equal(progress, 33);
  const aborted = await page.evaluate(() => (globalThis as { readerAborted?: boolean }).readerAborted);
  assert.equal(aborted, true);
  const recovery = fixtureGlb({ asset: { version: "2.0" } }, Buffer.alloc(0)).toString("base64");
  const result = await page.evaluate(async (input) => {
    const state = globalThis as typeof globalThis & BrowserState;
    return { nativeRestored: state.readerNativeRestored(), files: await state.readRemaining(input) };
  }, recovery);
  assert.deepEqual(result, { nativeRestored: true, files: [
    { name: "recovery.glb", contents: `data:model/gltf-binary;base64,${recovery}` },
  ] });
  const olderChooser = page.waitForEvent("filechooser");
  await page.getByRole("button", { name: "Open first model" }).click();
  await olderChooser;
  const retiredChooser = await page.evaluate(async () => {
    const state = globalThis as typeof globalThis & BrowserState;
    state.retirePreviousChooser();
    return { previous: (await state.previousSelection).length, detached: state.previousChooserDetached() };
  });
  assert.deepEqual(retiredChooser, { previous: 0, detached: true });
  const replacedProgress = await verifyDroppedFileReadCancellation(page, held, async () => {
    const nextChooser = page.waitForEvent("filechooser");
    await page.getByRole("button", { name: "Open second model" }).click();
    await (await nextChooser).setFiles({ name: "replacement.glb", mimeType: "model/gltf-binary", buffer: Buffer.from(recovery, "base64") });
    const chosen = await page.evaluate(() => (globalThis as typeof globalThis & BrowserState).readChosen());
    assert.deepEqual(chosen, [{ name: "replacement.glb", contents: `data:model/gltf-binary;base64,${recovery}` }]);
  });
  assert.equal(replacedProgress, 33);
  assert.equal(await page.evaluate(() => (globalThis as typeof globalThis & BrowserState).readerNativeRestored()), true);
  const encoding = await page.evaluate(() => (globalThis as typeof globalThis & BrowserState).compareModelEncoding());
  assert.deepEqual(errors, []);
  console.log("Chrome read 256 KiB, aborted the held slice, and verified the next GLB byte for byte after a new chooser superseded a drop.");
  if (encoding !== null) console.log(JSON.stringify(encoding));
} finally {
  await browser.close();
}
