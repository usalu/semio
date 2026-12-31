import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { type Page } from "playwright";
import { exportDrawing, findShootingWorker, replaceShootingWorker } from "./recovery-browser-support.ts";
import { inFlightAtLoss, installWireObserver, type RecoveryObservation } from "./recovery-wire-observer.ts";

const [url] = process.argv.slice(2);
assert(url && new URL(url).hostname === "127.0.0.1", "Pass a loopback Pages URL");
const browser = await launchBrowserV1({
  executablePath: process.env.CHROME_PATH, headless: true, args: ["--enable-unsafe-swiftshader"],
});
const saved = (page: Page) => page.locator('[data-semio-save-state="saved"]').waitFor({ timeout: 120000 });
const documentKey = (page: Page) => page.evaluate(() => localStorage.getItem("semio-local-documents:last"));

async function chooseShape(page: Page, before: string, after: string) {
  const selected = page.getByText(before, { exact: true });
  if (!await selected.isVisible()) await page.getByText("Window Options", { exact: true }).last().click();
  await selected.click();
  await page.getByRole("option", { name: after, exact: true }).click();
}

async function until<T>(read: () => T | undefined, what: string): Promise<T> {
  const deadline = Date.now() + 30000;
  for (;;) {
    const result = read();
    if (result !== undefined) return result;
    if (Date.now() >= deadline) throw new Error(what);
    await new Promise(resolve => setTimeout(resolve, 25));
  }
}

async function observeTrial() {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: "en-US", acceptDownloads: true });
  const observations: RecoveryObservation[] = [];
  let arm: ((event: RecoveryObservation) => void) | undefined;
  try {
    await installWireObserver(page, observation => {
      observations.push(observation);
      arm?.(observation);
    });
    assert((await page.goto(url!, { waitUntil: "domcontentloaded", timeout: 120000 }))?.ok());
    await page.locator(".semio-icon-render-host img").first().waitFor({ state: "visible", timeout: 120000 });
    await chooseShape(page, "Rectangle", "Ellipse");
    await page.getByText("Ellipse", { exact: true }).waitFor({ state: "visible" });
    await saved(page);
    const key = await documentKey(page);
    assert(key, "The fixture must exercise a browser-library document");
    const binding = await until(() => observations.findLast(event => event.kind === "opened" && event.browserKey === key),
      "The observer did not see the local browser document open");
    assert(binding.kind === "opened");
    const control = await until(() => observations.findLast(event => event.kind === "stored" && event.documentId === binding.documentId &&
      event.clientInstanceId === binding.clientInstanceId), "The observer did not see the control edit acknowledged");
    const restoreAt = observations.reduce((last, event) => Math.max(last, event.order), control.order);
    await chooseShape(page, "Ellipse", "Rectangle");
    await page.getByText("Rectangle", { exact: true }).waitFor({ state: "visible" });
    await saved(page);
    await until(() => observations.find(event => event.kind === "stored" && event.order > restoreAt &&
      event.documentId === binding.documentId && event.clientInstanceId === binding.clientInstanceId), "The restored rectangle was not acknowledged");
    const before = await exportDrawing(page);
    assert(!/<ellipse\b/u.test(before), "The saved baseline must use its rectangle shape");

    const worker = await findShootingWorker(page);
    let timer: ReturnType<typeof setTimeout>;
    const sent = new Promise<Extract<RecoveryObservation, { kind: "sent" }>>((resolve, reject) => {
      timer = setTimeout(() => reject(new Error("No matching local edit reached the backbone")), 15000);
      arm = event => {
        if (event.kind !== "sent" || event.documentId !== binding.documentId || event.clientInstanceId !== binding.clientInstanceId) return;
        arm = undefined;
        clearTimeout(timer);
        resolve(event);
      };
    });
    let edit: Awaited<typeof sent>;
    try {
      const shape = chooseShape(page, "Rectangle", "Ellipse");
      const failure = sent.then(async frame => {
        await replaceShootingWorker(page, worker);
        return frame;
      });
      [edit] = await Promise.all([failure, shape]);
    } finally {
      clearTimeout(timer!);
      arm = undefined;
    }

    const restart = page.locator("[data-semio-browser-recovery]").getByRole("button", { name: "Restart", exact: true });
    const automatic = page.getByText(/^The editor was restarted\. Your last action was not repeated\./u);
    await restart.or(automatic).first().waitFor({ state: "visible", timeout: 30000 });
    if (await restart.isVisible()) await restart.click();
    await saved(page);
    const flight = inFlightAtLoss(observations, edit);
    if (!flight) return false;
    assert.equal(await documentKey(page), key);
    const successor = await until(() => observations.find(event => event.kind === "opened" && event.order > flight.loss &&
      event.browserKey === key && event.clientInstanceId !== binding.clientInstanceId), "The successor did not reopen the browser document");
    assert(successor.kind === "opened" && successor.documentId === binding.documentId);
    const recovered = await exportDrawing(page);
    assert.notEqual(recovered, before);
    assert(/<ellipse\b/u.test(recovered), "The in-flight ellipse change disappeared during Worker recovery");
    const reloadAt = observations.length;
    assert((await page.reload({ waitUntil: "domcontentloaded", timeout: 120000 }))?.ok());
    await saved(page);
    assert.equal(await documentKey(page), key);
    const loaded = await until(() => observations.slice(reloadAt).find(event => event.kind === "opened" && event.browserKey === key),
      "Reload did not reopen the browser document");
    assert(loaded.kind === "opened" && loaded.documentId === binding.documentId);
    assert.equal(await exportDrawing(page), recovered);
    console.log(JSON.stringify({ inFlightEditSurvived: true, ...flight, sha256: createHash("sha256").update(recovered).digest("hex") }));
    return true;
  } finally {
    await page.context().close();
  }
}

try {
  let observed = false;
  for (let trial = 1; trial <= 4 && !observed; trial++) {
    observed = await observeTrial();
    if (!observed) console.log(JSON.stringify({ trial, result: "inconclusive", reason: "No exact sent-without-acknowledgement ordering at Worker loss" }));
  }
  assert(observed, "No trial observed an in-flight edit at Worker loss");
} finally {
  await browser.close();
}
