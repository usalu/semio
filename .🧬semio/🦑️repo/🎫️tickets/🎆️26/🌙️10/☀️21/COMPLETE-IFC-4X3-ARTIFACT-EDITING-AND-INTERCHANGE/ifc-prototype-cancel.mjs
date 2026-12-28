/** 🛑️ Exercises cancellation and superseding file input against the real prototype. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";

const [directory, scenarioFile, editedFile] = process.argv.slice(2);
const scenario = JSON.parse(await readFile(scenarioFile, "utf8"));
const edited = await readFile(editedFile);
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const { server, origin } = await serveStaticSite(resolve(directory));
const browser = await chromium.launch();
try {
  const page = await browser.newPage({ locale: "en-US", acceptDownloads: true });
  page.setDefaultTimeout(15000);
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  let gate;
  await page.route("**/wall.ifc", async route => {
    const request = gate;
    request.started.resolve();
    await request.release.promise;
    try { await route.fulfill({ body: edited, contentType: "application/x-ifc" }); }
    catch (error) { if (!route.request().failure()) throw error; }
    finally { request.finished.resolve(); }
  });
  const holdSample = () => {
    gate = { started: Promise.withResolvers(), release: Promise.withResolvers(), finished: Promise.withResolvers() };
    return gate;
  };
  const waitName = async expected => {
    const id = String(scenario.wall.entityId);
    await page.locator(`#entity option[value="${id}"]`).waitFor({ state: "attached" });
    await page.locator("#entity").selectOption(id);
    await page.waitForFunction(name => document.querySelector("#name")?.value === name, expected);
  };
  await page.goto(origin);
  assert.equal(await page.locator("#sample").isVisible(), false);
  await page.locator("#language").selectOption("en");
  await page.locator("#file").setInputFiles(editedFile);
  await waitName(scenario.wall.editedName);

  const cancelled = holdSample();
  await page.locator("#sample").click();
  await cancelled.started.promise;
  await page.locator("#cancel").click();
  await page.waitForFunction(() => document.querySelector("#status")?.textContent === "Cancelled");
  cancelled.release.resolve();
  await cancelled.finished.promise;
  await waitName(scenario.wall.editedName);

  const superseded = holdSample();
  await page.locator("#sample").click();
  await superseded.started.promise;
  await page.locator("#file").setInputFiles(scenario.sample);
  await waitName(scenario.wall.originalName);
  superseded.release.resolve();
  await superseded.finished.promise;
  await waitName(scenario.wall.originalName);

  const invalid = Buffer.from(edited);
  const encodedName = invalid.indexOf(Buffer.from(scenario.wall.editedName));
  assert.ok(encodedName >= 0);
  invalid[encodedName] = 0xff;
  assert.throws(() => new TextDecoder("utf-8", { fatal: true }).decode(invalid), TypeError);
  await page.locator("#file").setInputFiles({ name: "malformed.ifc", mimeType: "application/x-ifc", buffer: invalid });
  await page.waitForFunction(() => document.querySelector("#status")?.textContent === "The IFC file contains invalid UTF-8");
  await waitName(scenario.wall.originalName);
  await page.locator("#file").setInputFiles(editedFile);
  await waitName(scenario.wall.editedName);
  assert.deepEqual(errors, []);
  console.log("Cancellation and invalid input preserved the last model. The latest valid file opened successfully.");
} finally {
  await browser.close();
  await closeStaticSite(server);
}
