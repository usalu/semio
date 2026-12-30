import { expect, Forms, journeyForm, test } from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🧰️driver/🟦️.ts";

test.use({ locale: "de-DE" });

test("a second tab follows the first within a second and says document", async ({ page, context }, info) => {
  const forms = new Forms(page, "de", info), form = journeyForm("de");
  await forms.open();
  await forms.restore(form);
  const second = await context.newPage();
  await second.goto("./#forms", { waitUntil: "domcontentloaded" });
  const shown = second.locator('[data-ui-node-key="forms-view-try"]');
  await expect(shown).toContainText(form.title, { timeout: 180_000 });
  await expect(second.getByRole("status").filter({ hasText: "Dieses Dokument ist in einem anderen Tab" })).toBeVisible();
  for (const title of ["Erste Änderung", "Zweite Änderung"]) {
    await forms.restore({ ...form, title });
    await expect(shown).toContainText(title, { timeout: 2_000 });
  }
});

for (const [name, leave] of [["without leaving the field", false], ["right after leaving the field", true]] as const) {
  test(`an answer survives a reload ${name}`, async ({ page }, info) => {
    const forms = new Forms(page, "de", info), form = journeyForm("de");
    await forms.open();
    await forms.restore(form);
    await forms.press("start");
    await forms.answer("name").fill("Ada Lovelace");
    if (leave) await forms.answer("name").press("Tab");
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(forms.answer("name")).toHaveValue("Ada Lovelace", { timeout: 180_000 });
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(forms.answer("name")).toHaveValue("Ada Lovelace", { timeout: 180_000 });
  });
}
