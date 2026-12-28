/** 🚫️ A drawing stored by a newer version is refused and its stored head stays as it is: through drawing while it opens and
 * afterwards, renaming it in the library, saving it as a file, a second tab and a reload.
 * usage: node refused-newer.mjs <origin> ; WALK_CHANNEL=chrome for the installed browser. Needs golden.newerPack in the first
 * release record. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const kit = dirname(fileURLToPath(import.meta.url)), repo = resolve(kit, "../../../../../../../..");
const drawing = join(repo, "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing");
const record = JSON.parse(readFileSync(join(drawing, "🧪️tests/🧫️fixtures/🧊️first-release/🔣️.json"), "utf8"));
const origin = process.argv[2];
assert(origin, "<origin> required");
assert(record.golden.newerPack, "golden.newerPack is not recorded yet: run the draw first-release tests");

const readVarint = (bytes, at) => {
  let value = 0, scale = 1;
  for (;;) {
    const byte = bytes[at.i++];
    value += (byte & 0x7f) * scale;
    if (byte < 0x80) return value;
    scale *= 128;
  }
};
const varint = value => {
  const out = [];
  for (let rest = value; ; rest = Math.floor(rest / 128)) {
    if (rest < 128) return Buffer.from([...out, rest]);
    out.push((rest % 128) | 0x80);
  }
};
const withParentPack = (archive, pack) => {
  assert.equal(archive[0], 1, "document archive version");
  const at = { i: 1 }, length = readVarint(archive, at);
  return Buffer.concat([Buffer.from([1]), varint(pack.length), pack, archive.subarray(at.i + length)]);
};

const stored = page => page.evaluate(async () => {
  const database = await new Promise((done, failed) => { const request = indexedDB.open("semio-local-documents"); request.onsuccess = () => done(request.result); request.onerror = () => failed(request.error); });
  const all = (set, what) => new Promise(done => { const request = database.transaction(set).objectStore(set)[what](); request.onsuccess = () => done(request.result); });
  const keys = await all("heads", "getAllKeys"), heads = await all("heads", "getAll"), rows = await all("checkpoints", "getAllKeys"), checkpoints = await all("checkpoints", "getAll");
  database.close();
  return keys.map((key, index) => {
    const id = [key].flat()[0], head = heads[index], row = rows.findIndex(found => found[0] === id && found[1] === head.revision);
    return { id, revision: head.revision, sha256: head.sha256, bytes: row < 0 ? [] : Array.from(checkpoints[row].bytes) };
  });
});

const plant = (page, id, revision, sha256, bytes) => page.evaluate(async ({ id, revision, sha256, bytes }) => {
  const database = await new Promise(done => { const request = indexedDB.open("semio-local-documents"); request.onsuccess = () => done(request.result); });
  await new Promise((done, failed) => {
    const transaction = database.transaction(["heads", "checkpoints"], "readwrite"), held = new Uint8Array(bytes), savedAt = Date.now();
    transaction.objectStore("checkpoints").put({ sha256, savedAt, bytes: held }, [id, revision]);
    transaction.objectStore("heads").put({ revision, sha256, bytes: held.byteLength, savedAt }, [id]);
    transaction.oncomplete = done;
    transaction.onerror = () => failed(transaction.error);
  });
  database.close();
}, { id, revision, sha256, bytes });

const ready = page => page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 120000 });
const canvas = page => page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
const rectangle = async (page, from, to) => {
  if (!await canvas(page).isVisible()) return false;
  const box = await canvas(page).boundingBox(), at = ([x, y]) => [box.x + box.width * x, box.y + box.height * y];
  await page.keyboard.press("r");
  await page.mouse.move(...at(from));
  await page.mouse.down();
  await page.mouse.move(...at(to), { steps: 4 });
  await page.mouse.up();
  return true;
};
const library = async page => {
  await page.getByText("File", { exact: true }).first().click();
  await page.getByRole("menuitem", { name: /Documents in this browser/ }).first().click();
  await page.locator("[data-semio-document-id]").first().waitFor({ state: "visible" });
};

const load = createRequire(join(repo, "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs"));
const browser = await load("playwright").chromium.launch({ headless: true, ...(process.env.WALK_CHANNEL && { channel: process.env.WALK_CHANNEL }), args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
try {
  const context = await browser.newContext({ locale: "en", viewport: { width: 1600, height: 1000 }, acceptDownloads: true });
  await context.addInitScript(() => { delete window.showSaveFilePicker; });
  let page = await context.newPage();
  await page.goto(origin);
  await ready(page);
  assert(await rectangle(page, [0.3, 0.3], [0.5, 0.5]), "the editor shows no canvas");
  await page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible" });
  await delay(2000);
  const before = (await stored(page)).find(entry => entry.bytes.length > 0);
  assert(before, "no document was stored");
  await page.close();

  const helper = await context.newPage();
  await helper.route("**/*", route => route.fulfill({ contentType: "text/html", body: "<!doctype html>" }));
  await helper.goto(origin);
  const newer = withParentPack(Buffer.from(before.bytes), Buffer.from(record.golden.newerPack, "hex"));
  const planted = { id: before.id, revision: before.revision + 1, sha256: createHash("sha256").update(newer).digest("hex") };
  await plant(helper, planted.id, planted.revision, planted.sha256, [...newer]);
  await helper.close();

  const unchanged = async (reader, after) => {
    await delay(3000);
    const head = (await stored(reader)).find(entry => entry.id === planted.id);
    assert.deepEqual([head?.revision, head?.sha256], [planted.revision, planted.sha256], `the stored head changed after ${after}`);
    console.log(`unchanged after ${after}`);
  };

  page = await context.newPage();
  await page.goto(origin);
  for (let attempt = 0; attempt < 40; attempt++) {
    await rectangle(page, [0.55, 0.55], [0.7, 0.7]).catch(() => false);
    await delay(100);
  }
  await ready(page);
  await delay(5000);
  await unchanged(page, "drawing while it opens");
  console.log("the page says:", (await page.locator('[role="alert"], [role="status"]').allInnerTexts()).join(" | ").slice(0, 600));
  console.log("save state:", await page.locator("[data-semio-save-state]").first().getAttribute("data-semio-save-state").catch(() => "none"));
  await rectangle(page, [0.2, 0.6], [0.35, 0.75]);
  await unchanged(page, "drawing after the refusal");

  await library(page);
  const row = page.locator(`[data-semio-document-id="${planted.id}"]`);
  await row.locator('[data-semio-action="rename"]').click();
  await page.keyboard.press(process.platform === "darwin" ? "Meta+a" : "Control+a");
  await page.keyboard.type("Newer drawing");
  await page.keyboard.press("Enter");
  await unchanged(page, "renaming it in the library");

  const download = page.waitForEvent("download", { timeout: 30000 });
  await row.locator('[data-semio-action="save"]').click();
  const saved = readFileSync(await (await download).path());
  await unchanged(page, "saving it as a file");
  assert.equal(createHash("sha256").update(saved).digest("hex"), planted.sha256, "the saved file is not the stored newer drawing");

  const other = await context.newPage();
  await other.goto(origin);
  await ready(other).catch(() => undefined);
  const takeover = other.getByRole("button", { name: "Edit here (take over from the other tab)", exact: true }).first();
  if (await takeover.isVisible()) await takeover.click();
  await rectangle(other, [0.6, 0.2], [0.75, 0.35]);
  await unchanged(other, "a second tab");
  await other.reload();
  await ready(other).catch(() => undefined);
  await unchanged(other, "a reload");
  console.log("PASS refused newer drawing is kept — REAL FILE PICKERS SWITCHED OFF (the save picker; the download link was walked)");
} finally {
  await browser.close();
}
