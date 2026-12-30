import assert from "node:assert/strict";

const terms = {
  "en-US": { stock: "Glulam GL24h 100 × 400", property: "Product standard", reset: "Reset to default: Product standard", unknown: "not known", skip: "Skip" },
  "de-DE": { stock: "BSH GL24h 100 × 400", property: "Produktnorm", reset: "Auf Vorgabe zurücksetzen: Produktnorm", unknown: "nicht bekannt", skip: "Überspringen" },
};

export async function dismissIntroduction(page, labels) {
  const veil = page.locator('[data-slot="introduction-veil"]');
  if (!await veil.isVisible()) return;
  const skip = veil.getByRole("button", { name: new RegExp(labels.skip, "iu") }).first();
  if (await skip.count()) await skip.click({ force: true, timeout: 5000 });
  else await page.keyboard.press("Escape");
  await veil.waitFor({ state: "detached", timeout: 5000 });
}

/** 💾️ Observes document persistence after an interaction and then checks its projected value. */
export async function verifySavedChange(page, change, expectValue, settleWithoutSaveStatus = 3500) {
  const status = page.locator("[data-semio-save-state]");
  const started = await status.count()
    ? page.locator('[data-semio-save-state="saving"]').first().waitFor({ state: "attached", timeout: 6000 }).then(() => true, () => false)
    : Promise.resolve(false);
  await change();
  await expectValue();
  if (await started) await page.locator('[data-semio-save-state="saved"]').first().waitFor({ state: "attached", timeout: 15_000 });
  else await page.waitForTimeout(settleWithoutSaveStatus);
}

/** 🪵️ Edits, reloads and clears an authored stock property in one independent browser context. */
export async function exerciseStockDetails(page, url, locale, settleWithoutSaveStatus = 3500) {
  const labels = terms[locale];
  assert.ok(labels, "Unknown Sourcing locale");
  const pool = page.getByRole("tabpanel", { name: "Pool", exact: true });
  const details = page.getByRole("tabpanel", { name: "Details", exact: true });
  const select = async () => {
    const stock = pool.getByText(labels.stock, { exact: true }).first();
    await stock.waitFor({ timeout: 60_000 });
    await dismissIntroduction(page, labels);
    await stock.click({ timeout: 15_000 });
    if (!await details.isVisible()) await page.getByRole("tab", { name: "Details", exact: true }).click({ timeout: 8000 });
    await details.getByText(labels.stock, { exact: true }).first().waitFor({ timeout: 10_000 });
  };
  const field = details.getByRole("combobox", { name: labels.property, exact: true });
  const expectValue = value => page.waitForFunction(({ label, value }) =>
    [...document.querySelectorAll('[role="combobox"]')].some(element =>
      element.getAttribute("aria-label") === label && (element instanceof HTMLInputElement ? element.value : element.textContent.trim()) === value),
  { label: labels.property, value }, { timeout: 12_000 });
  const faults = [];
  const notice = error => faults.push(error.message);
  page.on("pageerror", notice);
  try {
    await page.goto(url, { waitUntil: "domcontentloaded" });
    await select();
    await expectValue("EN 14080");
    await field.click();
    const update = page.getByRole("option", { name: "EN 14081-1", exact: true }).filter({ visible: true }).first();
    await verifySavedChange(page, () => update.click(), () => expectValue("EN 14081-1"), settleWithoutSaveStatus);
    await page.reload({ waitUntil: "domcontentloaded" });
    await select();
    await expectValue("EN 14081-1");
    const reset = details.getByRole("button", { name: labels.reset, exact: true });
    await verifySavedChange(page, () => reset.click(), () => expectValue(labels.unknown), settleWithoutSaveStatus);
    await page.reload({ waitUntil: "domcontentloaded" });
    await select();
    await expectValue(labels.unknown);
    await reset.waitFor({ state: "detached", timeout: 8000 });
    assert.deepEqual(faults, [], locale);
    return { initial: "EN 14080", selected: "EN 14081-1", reset: labels.unknown, resetPersisted: true };
  } finally { page.off("pageerror", notice); }
}

/** 🎚️ Checks that one released slider gesture is immediately reversible in both visible projections. */
export async function exerciseSliderHistory(page, locale) {
  const labels = terms[locale];
  assert.ok(labels, "Unknown Sourcing locale");
  const pool = page.getByRole("tabpanel", { name: "Pool", exact: true });
  const details = page.getByRole("tabpanel", { name: "Details", exact: true });
  const row = pool.locator('tbody tr[data-row-id="wood-slabs-clt-160-5s"]');
  await row.waitFor({ state: "visible", timeout: 60_000 });
  await row.locator("td").nth(1).click();
  if (!await details.isVisible()) await page.getByRole("tab", { name: "Details", exact: true }).click();
  const node = key => details.locator(`[id$="/${key}"], [data-ui-node-key="${key}"]`).first();
  const slider = node("sourcing-field-length-slider");
  if (!await slider.count()) {
    const section = node("sourcing-details-section");
    const control = await section.locator('input, [role="combobox"]').count() ? section.locator('input, [role="combobox"]').first() : section;
    await control.click();
    const titles = await page.getByRole("option").allInnerTexts();
    await page.keyboard.press("Escape");
    for (const title of titles) {
      await control.click();
      await page.getByRole("option", { name: title.trim(), exact: true }).click();
      if (await slider.count()) break;
    }
  }
  await slider.waitFor({ state: "visible", timeout: 30_000 });
  await slider.scrollIntoViewIfNeeded();
  const field = node("sourcing-field-length").locator("input").first();
  const readout = slider.locator('xpath=ancestor::*[.//*[@data-slot="slider-value"]][1]').locator('[data-slot="slider-value"]').first();
  const dimensions = row.locator("td").nth(4);
  const sample = async () => ({ value: await field.inputValue(), readout: (await readout.innerText()).trim(), dimensions: (await dimensions.innerText()).replace(/\s+/gu, " ").trim() });
  const wait = async (predicate, description) => {
    const deadline = Date.now() + 60_000;
    let state;
    while (Date.now() < deadline) {
      state = await sample();
      if (predicate(state)) return state;
      await page.waitForTimeout(100);
    }
    assert.fail(`${locale}: ${description}: ${JSON.stringify(state)}`);
  };
  const before = await wait(state => state.value && state.readout === state.value && state.dimensions && state.dimensions !== "…", "initial length");
  const thumb = await slider.locator('[data-slot="slider-thumb"]').boundingBox();
  const track = await slider.locator('[data-slot="slider-track"]').boundingBox();
  assert.ok(thumb && track && track.width > 0, "Slider gesture requires a visible thumb and track");
  const x = thumb.x + thumb.width / 2, y = thumb.y + thumb.height / 2;
  const target = track.x + track.width * ((x - track.x) / track.width > 0.5 ? 0.2 : 0.8);
  await page.mouse.move(x, y);
  await page.mouse.down();
  let preview;
  try {
    await page.mouse.move(target, y, { steps: 12 });
    preview = await wait(state => state.dimensions !== before.dimensions && state.value && state.readout !== before.readout, "drag preview");
  } finally { await page.mouse.up(); }
  const after = await wait(state => state.value !== before.value && state.value === state.readout && state.dimensions !== before.dimensions, "released drag");
  await page.evaluate(() => document.activeElement?.blur());
  await page.keyboard.press("ControlOrMeta+z");
  const undone = await wait(state => state.value === before.value && state.readout === before.readout && state.dimensions === before.dimensions, "one undo");
  await page.keyboard.press("ControlOrMeta+Shift+z");
  const redone = await wait(state => state.value === after.value && state.readout === after.readout && state.dimensions === after.dimensions, "one redo");
  return { row: "wood-slabs-clt-160-5s", before, preview, after, undone, redone };
}
