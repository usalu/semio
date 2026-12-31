import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { type Page } from "playwright";
import { GUEST_CRASH_WINDOW_MS_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts";
import { crashShootingWorker, exportDrawing, findShootingWorker, observeShootingWorkersV1, replaceShootingWorker } from "./recovery-browser-support.ts";

async function readyDrawing(page: Page, expected: string, previousInstance?: string) {
  await page.waitForFunction(async ({ expected, previousInstance }) => {
    const drawing = document.querySelector<HTMLImageElement>(".semio-icon-render-host img");
    const instance = drawing?.closest("[data-surface-session-instance-id]")?.getAttribute("data-surface-session-instance-id");
    if (!instance || instance === previousInstance || drawing?.src !== expected || !drawing.complete || !drawing.naturalWidth
      || document.querySelector("[data-semio-starting-cover], [data-semio-browser-recovery]")) return false;
    try { await drawing.decode(); } catch { return false; }
    return drawing.isConnected;
  }, { expected, previousInstance }, { timeout: 90000 });
  await page.locator('[data-semio-save-state="saved"]').waitFor({ timeout: 120000 });
}

const [url] = process.argv.slice(2);
assert(url && new URL(url).hostname === "127.0.0.1", "Pass a loopback Pages URL");
const browser = await launchBrowserV1({
  executablePath: process.env.CHROME_PATH, headless: true, args: ["--enable-unsafe-swiftshader"],
});
try {
  const options = { viewport: { width: 1440, height: 900 }, locale: "en-US", acceptDownloads: true };
  const page = await browser.newPage(options);
  await page.addInitScript(observeShootingWorkersV1);
  await page.addInitScript(() => { Reflect.deleteProperty(window, "showSaveFilePicker"); });
  assert((await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }))?.ok());
  const saved = () => page.locator('[data-semio-save-state="saved"]').waitFor({ timeout: 120000 });
  const documentKey = () => page.evaluate(() => localStorage.getItem("semio-local-documents:last"));
  const image = page.locator(".semio-icon-render-host img").first();
  await image.waitFor({ timeout: 120000 });
  const original = await image.getAttribute("src");
  await page.getByText("Window Options", { exact: true }).last().click();
  await page.getByText("Rectangle", { exact: true }).click();
  await page.getByRole("option", { name: "Ellipse", exact: true }).click();
  await page.waitForFunction(previous => {
    const preview = document.querySelector<HTMLImageElement>(".semio-icon-render-host img");
    return preview?.complete && preview.naturalWidth > 0 && preview.src !== previous;
  }, original, { timeout: 30000 });
  await saved();
  const originalKey = await documentKey();
  assert(originalKey, "The fixture must exercise a browser-library document");
  const drawing = await exportDrawing(page);
  assert(/<ellipse\b/u.test(drawing));
  const expectedPreview = await image.getAttribute("src");
  assert(expectedPreview, "The saved ellipse has no preview");

  const notice = page.getByText("The editor was restarted. Your last action was not repeated.", { exact: true });
  console.log("Locating the first Shooting Worker");
  const first = await findShootingWorker(page);
  const started = Date.now();
  await replaceShootingWorker(page, first);
  await notice.waitFor({ state: "visible", timeout: GUEST_CRASH_WINDOW_MS_V1 });
  console.log("Locating the replacement Shooting Worker");
  const second = await findShootingWorker(page);
  assert(Date.now() - started < GUEST_CRASH_WINDOW_MS_V1, "The two injected failures did not fit in the recovery window");
  const stoppedInstance = await image.evaluate(drawing => drawing.closest("[data-surface-session-instance-id]")?.getAttribute("data-surface-session-instance-id"));
  assert(stoppedInstance, "The restarted drawing has no editor instance");
  await crashShootingWorker(second);
  console.log("Both Shooting Workers crashed");

  const stopped = page.locator('[data-semio-guest-recovery="stopped"]');
  await stopped.getByText("The editor keeps stopping and was not restarted again.", { exact: true }).waitFor({ timeout: 30000 });
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await stopped.getByRole("button", { name: "Download the stored file", exact: true }).click();
  const download = await pending;
  const copyName = download.suggestedFilename();
  assert.match(copyName, /\.semio-document$/u);
  const archive = await download.createReadStream();
  assert(archive, "The stopped editor did not return a readable archive");
  const chunks: Buffer[] = [];
  for await (const chunk of archive) chunks.push(Buffer.from(chunk));
  const copy = Buffer.concat(chunks);
  const magic = Buffer.from("semio-document\n");
  assert(copy.subarray(0, magic.length).equals(magic), "The saved copy is not a browser-library document");
  console.log("Downloaded the stored recovery document");
  await stopped.getByRole("button", { name: "Try again", exact: true }).click();
  await stopped.waitFor({ state: "hidden", timeout: 30000 });
  await readyDrawing(page, expectedPreview, stoppedInstance);
  assert.equal(await documentKey(), originalKey);
  console.log("The retried editor rendered the original drawing");
  assert.equal(await exportDrawing(page, "export immediately after retry"), drawing, "The retry changed the saved drawing");
  assert((await page.reload({ waitUntil: "domcontentloaded", timeout: 120000 }))?.ok());
  await readyDrawing(page, expectedPreview);
  assert.equal(await documentKey(), originalKey);
  console.log("The retried drawing rendered after reload");
  assert.equal(await exportDrawing(page, "export after reloading the retried editor"), drawing, "The drawing changed after reloading the retried editor");
  await page.context().close();

  const restored = await browser.newPage(options);
  await restored.addInitScript(() => { Reflect.deleteProperty(window, "showOpenFilePicker"); });
  assert((await restored.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }))?.ok());
  await restored.locator(".semio-icon-render-host img").first().waitFor({ timeout: 120000 });
  const skip = restored.getByRole("button", { name: "Skip", exact: true });
  if (await skip.isVisible()) await skip.click();
  await restored.getByText("File", { exact: true }).first().click();
  const [chooser] = await Promise.all([
    restored.waitForEvent("filechooser", { timeout: 30000 }),
    restored.getByText("Open file…", { exact: true }).first().click(),
  ]);
  await chooser.setFiles({ name: copyName, mimeType: "application/octet-stream", buffer: copy });
  await readyDrawing(restored, expectedPreview);
  console.log("The imported recovery archive rendered in a clean browser context");
  assert.equal(await exportDrawing(restored, "export after importing the stored backup"), drawing, "The downloaded recovery archive did not restore the saved drawing");
  console.log(JSON.stringify({
    stoppedAfterRepeatedWorkerFailure: true, archiveBytes: copy.length,
    archiveSha256: createHash("sha256").update(copy).digest("hex"), reopenedSameDrawing: true, importedRecoveryCopy: true,
  }));
} finally {
  await browser.close();
}
