/** 🌐 Compares exact viewport pixels, diagnostics and native downloads on two pinned IFC models. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";

const work = resolve(import.meta.dirname, "🗑️generated");
const baseline = { directory: resolve(work, "r366-owner-auth"), pin: "9b6e2640b1c7fe54c64576928e11d4ead07e86f42af3a5303275331736694dfc" };
const candidate = { directory: resolve(work, "adapt-auth"), pin: "9b229d8d4ad51233889e78ec6ac12ad05c3762b5171c3e2cc2d912bb8f8bb0ed" };
const archive = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures");
const cases = [
  ["official/beam-curved-i-shape-tessellated.ifc", "aaf49fa0c33cb7d19d53b9d5f6e8a3f2d7c79356238eff3b973a10f2cfff0fd7"],
  ["official-cert/Building-Landscaping.ifc", "93253acebf6c2d9bfeb1300c3c8d2fdf663ea24746e5cddb8392aaf50f9a0ca8"],
];
if(Bun.argv.includes("--more-fixtures")) cases.splice(0,cases.length,
  ["official-cert/Infra-Landscaping.ifc","378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca"],
  ["official-cert/Infra-Bridge.ifc","97e84cb93e07bfbedbc1bdc57aef161f4998e09accd77175dd0561af2ab4ffab"],
  ["official/tessellation-with-pixel-texture.ifc","522788afc44ba467730e2b8b521d4baa334df299598a6595ffd430c16a0f7e5e"],
);
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const verify = async () => {
  for (const site of [baseline, candidate]) assert.equal((await readPinnedStandaloneIfcSite(site.directory, site.pin)).size, 10);
};
await verify();
const hosting = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite, closeStaticSite } = await import(pathToFileURL(hosting).href);
const sites = await Promise.all([serveStaticSite(baseline.directory), serveStaticSite(candidate.directory)]);
const browser = await chromium.launch();
try {
  for (const [file, pin] of cases) {
    const path = resolve(archive, file!), bytes = await readFile(path);
    assert.equal(hash(bytes), pin);
    const results=[];
    for (const site of sites) {
      const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, acceptDownloads: true });
      page.setDefaultTimeout(25000);
      try {
        const errors: string[] = [];
        page.on("pageerror", error => errors.push(error.message));
        await page.goto(site.origin);
        await page.locator("#language").selectOption("en");
        await page.locator("#editor").waitFor({ state: "visible" });
        await page.locator("#file").setInputFiles(path);
        if(file==="official/tessellation-with-pixel-texture.ifc"){
          await page.locator("#entity").selectOption("43");
          await page.locator("#type-preview").click();
          await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Type geometry"));
        }else{
          await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Ready") &&
            document.querySelector("#frame-controls")?.hasAttribute("hidden") &&
            !(document.querySelector("#download-preview") as HTMLButtonElement)?.disabled);
        }
        await page.evaluate(() => new Promise<void>(complete => requestAnimationFrame(() => requestAnimationFrame(() => complete()))));
        const pixels = await page.locator("#view").evaluate(async (canvas: HTMLCanvasElement) => {
          const image = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
          const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", image.data));
          return { width: canvas.width, height: canvas.height, sha: [...digest].map(byte => byte.toString(16).padStart(2, "0")).join("") };
        });
        const status = await page.locator("#status").textContent();
        await page.locator("#diagnostics").evaluate((detail: HTMLDetailsElement) => {
          detail.open=true;
          detail.dispatchEvent(new Event("toggle"));
        });
        const findings = await page.locator("#diagnostic-rows").textContent();
        const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
        const received = await readFile(await download.path());
        assert.deepEqual(received, bytes);
        assert.deepEqual(errors, []);
        results.push({ pixels, status, findings, native: hash(received) });
      } finally { await page.close(); }
    }
    assert.deepEqual(results[0], results[1]);
    console.log(JSON.stringify({ file, ...results[0] }));
  }
  await verify();
} finally {
  await browser.close();
  for (const site of sites) await closeStaticSite(site.server);
}
