import assert from "node:assert/strict";

/** 🗣️ Checks authored German example and solver labels through the mounted UI. */
export async function inspectGerman(page, dimension, { startupTimeout = 90000, awaitReady } = {}) {
  assert.ok(dimension === "2d" || dimension === "3d");
  const language = await page.evaluate(() => navigator.languages[0]);
  assert.match(language, /^de(?:-|$)/i, "The browser context must request German");
  const picker = page.getByRole("combobox", { name: "Beispiel", exact: true });
  await picker.waitFor({ state: "visible", timeout: startupTimeout });
  await picker.click();
  const example = dimension === "2d" ? "Gebogene Schienen" : "Mischpalette mit Kartons";
  await page.getByRole("option", { name: example, exact: true }).click();
  await awaitReady?.();
  const key = dimension === "2d" ? "linearCurve" : "objective";
  const control = page.locator(`[data-ui-node-key="nest-nest${dimension}-inspector.${key}.control"]`).first();
  if (!await control.isVisible()) await page.getByRole("button", { name: "Inspektion", exact: true }).click();
  await control.waitFor({ state: "visible", timeout: startupTimeout });
  await awaitReady?.();
  if (dimension === "2d") {
    assert.equal(await control.getAttribute("aria-label"), "Zielpunkte: x,y; x,y");
    const value = await control.inputValue();
    assert.ok(value.includes(";"), "The selected curve example must show its target points");
    return { language, example, control: "Zielpunkte: x,y; x,y" };
  }
  assert.equal(await control.getAttribute("aria-label"), "Solverziel");
  await control.click();
  const subset = page.getByRole("option", { name: "Teilmengensumme (Volumen)", exact: true });
  await subset.waitFor({ state: "visible", timeout: startupTimeout });
  await page.keyboard.press("Escape");
  return { language, example, control: "Solverziel", subset: "Teilmengensumme (Volumen)" };
}
