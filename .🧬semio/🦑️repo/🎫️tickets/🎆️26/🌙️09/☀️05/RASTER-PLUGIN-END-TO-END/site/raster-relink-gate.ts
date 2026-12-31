/** 🧱️ Rows of the fifth relink: forty layers, the placeholder of a picture that is still importing, and panning with Space held. */
import assert from "node:assert/strict";
import type { Page } from "playwright";
import { artifactLayer } from "../🔬️raster-check-driver.ts";
import { frameTimes } from "../🔬️raster-check-harness.ts";
import { waitForDocumentOpening } from "./raster-opening-gate.ts";
import { offerPictureFixtureV1, patternImage, releasePictureFixturesV1 } from "./raster-pattern-fixture.ts";

type Gate = { exportPixels(page: Page): Promise<{ data: Buffer }>; emptyExample(page: Page): Promise<void> };
type Layer = { id: string; name: string; kind: string; imageKey?: string; width?: number; height?: number; children?: Layer[] };
const composite = '[data-surface-id$=":raster-composite"]';
const limit = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);
const layers = async (page: Page) => JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as Layer[];
const tree = async (page: Page) => {
  const walk = (rows: Layer[]): string => rows.map((row) => (row.children ? `${row.id}[${walk(row.children)}]` : row.id)).join(",");
  return walk(await layers(page));
};
const until = async (page: Page, test: () => Promise<boolean>, message: string) => {
  const deadline = Date.now() + limit;
  while (!await test()) {
    assert.ok(Date.now() < deadline, message);
    await page.waitForTimeout(250);
  }
};

/** 🥞️ Forty pixel layers can be added, reordered, grouped, saved and reopened. */
export async function verifyFortyLayers(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const started = performance.now();
  assert.equal(String(await page.evaluate('window.__h.menu("Actions", "Add Layer")')), "ok");
  const execute = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first();
  await execute.waitFor({ timeout: limit });
  const kind = page.getByRole("combobox", { name: "Kind", exact: true }).filter({ visible: true }).first();
  if (await kind.count()) {
    await kind.press("ArrowDown");
    await page.getByRole("option", { name: /pixel/iu }).first().click();
  }
  const layerTiming = await frameTimes(page, async () => {
    for (let count = 2; count <= 40; count++) {
      await execute.and(page.locator(':not([aria-disabled="true"])')).click({ timeout: limit });
      await until(page, async () => (await layers(page)).length === count, `Layer ${count} must arrive`);
    }
  });
  console.log(`Step forty layers added in ${Math.round(performance.now() - started)} ms`, JSON.stringify(layerTiming));
  const ids = (await layers(page)).map(layer => layer.id);
  assert.equal(new Set(ids).size, 40, "The added layers must have distinct identities");
  const stack = await layers(page);
  const top = stack.at(-1)!;
  const { row } = await artifactLayer(page, top.name);
  await row.press("Enter");
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: limit });
  const arrange = async () => {
    const tab = page.getByRole("button", { name: "Arrange", exact: true }).filter({ visible: true }).first();
    if (await tab.getAttribute("aria-pressed") !== "true") await tab.click();
  };
  const action = (name: string) => page.getByText(name, { exact: true }).filter({ visible: true }).first();
  const added = await tree(page);
  await arrange();
  await action("Move Layers Down").click({ timeout: limit });
  await until(page, async () => await tree(page) !== added, "Lower Layer must reorder the stack");
  await artifactLayer(page, top.name);
  const stackRows = page.getByRole("treeitem").filter({ has: page.getByText(top.name, { exact: true }), visible: true });
  await stackRows.first().press("Enter");
  await stackRows.nth(1).click({ modifiers: ["Shift"] });
  await until(page, async () => await stackRows.and(page.getByRole("treeitem", { selected: true })).count() >= 2, "Two layers must be selected");
  await arrange();
  await action("Group Layers").click({ timeout: limit });
  await until(page, async () => (await layers(page)).some((layer) => layer.children?.length === 2), "Grouping two layers must make a group of two");
  const grouped = await tree(page), pixels = (await gate.exportPixels(page)).data;
  await page.waitForTimeout(5000);
  await page.reload({ waitUntil: "commit" });
  await (await page.waitForFunction(() => document.querySelector("[data-semio-os-ready]"), undefined, { polling: 250, timeout: limit })).dispose();
  await until(page, async () => await tree(page) === grouped, "A reload must keep the order and the group");
  await waitForDocumentOpening(page, limit);
  assert.ok((await gate.exportPixels(page)).data.equals(pixels), "A reload must keep the pixels");
}

const placeholder = (page: Page) => page.locator("[data-paint2d-pending-picture]");
const chip = (page: Page) => page.locator("[data-paint2d-pending-import]");
const gone = (page: Page) => until(page, async () => await placeholder(page).count() === 0 && await chip(page).count() === 0, "The placeholder and its chip must disappear");

async function appears(page: Page, size: string): Promise<void> {
  await placeholder(page).first().waitFor({ state: "attached", timeout: limit }).catch(async (error: unknown) => {
    console.log("Pending import diagnostic", { layers: await layers(page), notices: await page.locator("[data-notice-code], [role=status]").allTextContents(), chips: await chip(page).count() });
    throw error;
  });
  const waited = Math.round(Number(await page.evaluate("performance.now() - window.__given")));
  console.log(`Step placeholder ${size} shown after ${waited} ms`);
  assert.equal(await placeholder(page).first().getAttribute("data-paint2d-pending-picture"), size, "The placeholder has the final size");
  assert.ok(waited <= 1000, `The placeholder must appear within 1 s, took ${waited} ms`);
}

/** 🫥️ A picked photo is shown as importing at once, and the marker leaves when it lands, is cancelled or fails. */
export async function verifyPendingPicture(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const photo = await patternImage(2000, 2000, "jpeg");
  const importTiming = await frameTimes(page, async () => {
    assert.match(await offerPictureFixtureV1(page, "lands.jpg", "image/jpeg", photo), /^fed lands[.]jpg /u);
    await appears(page, "2000x2000");
    await until(page, async () => (await layers(page)).length === 2, "The photo must land");
    await gone(page);
  });
  console.log("4 MP accepted import frame measurement", JSON.stringify(importTiming));
  await releasePictureFixturesV1(page);
  const witness = process.env.RASTER_IMPORT_WITNESS === "1" ? await page.evaluateHandle(() => {
    const rows: object[] = [];
    const record = (event: Event) => {
      const button = event.target instanceof Element ? event.target.closest("button") : null;
      if (!button?.closest("[data-paint2d-pending-import]") || rows.length >= 12) return;
      rows.push({ event: event.type, label: button.getAttribute("aria-label"), chips: [...document.querySelectorAll("[data-paint2d-pending-import] [role=progressbar]")].map((bar) => ({ file: bar.getAttribute("aria-label"), percent: bar.getAttribute("aria-valuenow") })) });
    };
    document.addEventListener("pointerdown", record, true);
    document.addEventListener("click", record, true);
    const notices = new Set<string>();
    const observer = new MutationObserver(() => {
      for (const element of document.querySelectorAll("[data-notice-code]")) {
        const code = element.getAttribute("data-notice-code");
        if (code && notices.size < 12 && /import|file/u.test(code)) notices.add(code);
      }
    });
    observer.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["data-notice-code"] });
    return () => {
      document.removeEventListener("pointerdown", record, true);
      document.removeEventListener("click", record, true);
      observer.disconnect();
      return { rows, notices: [...notices] };
    };
  }) : undefined;
  try {
    assert.match(await offerPictureFixtureV1(page, "cancelled.jpg", "image/jpeg", photo), /^fed cancelled[.]jpg /u);
    await appears(page, "2000x2000");
    let cancelMilliseconds = 0;
    const cancelTiming = await frameTimes(page, async () => {
      const started = performance.now();
      await chip(page).first().getByRole("button", { name: "Cancel import", exact: true }).click();
      await gone(page);
      cancelMilliseconds = Math.round(performance.now() - started);
    });
    console.log("4 MP cancellation frame measurement", JSON.stringify({ milliseconds: cancelMilliseconds, ...cancelTiming }));
    await page.waitForTimeout(20_000);
    assert.equal((await layers(page)).length, 2, "A cancelled import must not arrive");
  } finally {
    if (witness) {
      console.log("Raster preview cancel witness", JSON.stringify(await witness.evaluate((finish) => finish())));
      await witness.dispose();
    }
  }
  await releasePictureFixturesV1(page);
  const refusal = await page.evaluateHandle(() => {
    const seen: { code: string; text: string }[] = [];
    const observer = new MutationObserver(() => {
      for (const notice of document.querySelectorAll("[data-notice-code]")) {
        const code = notice.getAttribute("data-notice-code") ?? "";
        const text = notice.textContent?.trim().slice(0, 320) ?? "";
        if (!text || notice.getClientRects().length === 0 || seen.some(row => row.code === code && row.text === text)) continue;
        seen.push({ code, text });
        if (seen.length > 16) seen.shift();
      }
    });
    observer.observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true });
    return { seen, disconnect: () => observer.disconnect() };
  });
  try {
    assert.match(await offerPictureFixtureV1(page, "broken.jpg", "image/jpeg", Buffer.from("not a picture")), /^fed broken[.]jpg /u);
    await (await page.waitForFunction(({ seen }) => seen.some(row => row.text.includes("broken.jpg")), refusal, { timeout: 45_000 })).dispose();
  } catch (error) {
    console.log("Corrupt picture refusal trace", await refusal.evaluate(({ seen }) => seen), { layers: await layers(page), notices: await page.locator("[data-notice-code], [role=status]").allTextContents(), chips: await chip(page).count() });
    throw error;
  } finally {
    await refusal.evaluate(({ disconnect }) => disconnect()).catch(() => undefined);
    await refusal.dispose();
  }
  await gone(page);
  const preserved = await layers(page);
  assert.equal(preserved.length, 2, "A broken file must not change the document");
  const originalIds = preserved.map(layer => layer.id);
  const retry = await patternImage(256, 192, "png");
  try {
    assert.match(await offerPictureFixtureV1(page, "recovery.png", "image/png", retry), /^fed recovery[.]png /u);
    await until(page, async () => {
      const current = await layers(page);
      return current.length === preserved.length + 1 && current.some(layer => !originalIds.includes(layer.id) && !!layer.imageKey);
    }, "A new picture import must succeed after cancellation and refusal");
    await gone(page);
    const recovered = await layers(page);
    assert.deepEqual(recovered.filter(layer => originalIds.includes(layer.id)), preserved);
    console.log("Passed a new picture import after cancellation and refusal");
  } finally { await releasePictureFixturesV1(page); }
}

/** ✋️ Holding Space and dragging moves the view and paints nothing. */
export async function verifySpacePan(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const surface = page.locator(composite).first(), editor = surface.getByRole("application").first();
  await editor.focus();
  await page.keyboard.press("b");
  await page.waitForTimeout(3000);
  const before = (await gate.exportPixels(page)).data;
  await editor.focus();
  const shown = await surface.locator("canvas").first().screenshot(), box = (await surface.locator("canvas").first().boundingBox())!;
  await page.keyboard.down("Space");
  await page.mouse.move(box.x + box.width * 0.5, box.y + box.height * 0.5);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width * 0.3, box.y + box.height * 0.3, { steps: 10 });
  await page.mouse.up();
  await page.keyboard.up("Space");
  await page.waitForTimeout(3000);
  assert.ok(!(await surface.locator("canvas").first().screenshot()).equals(shown), "The view must move");
  assert.ok((await gate.exportPixels(page)).data.equals(before), "Panning must not paint");
}
