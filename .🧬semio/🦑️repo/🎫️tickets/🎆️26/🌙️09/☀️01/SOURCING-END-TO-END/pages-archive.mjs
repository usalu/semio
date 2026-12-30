import assert from "node:assert/strict";

const magic = Buffer.from([0x89, 0x53, 0x45, 0x4d, 0x0d, 0x0a, 0x1a, 0x0a]);

async function transferCommand(page, action) {
  const category = page.locator('[id="command.category.transfer"]');
  if (!await category.isVisible()) await page.locator('[id="framework.category.command"]').click({ timeout: 5000 });
  const control = page.locator(`[id^="command."][id$=".${action}"]:not([id^="command.category."])`).first();
  if (!await control.isVisible()) await category.click({ timeout: 5000 });
  await control.click({ timeout: 10000 });
}

/** 📦️ Checks portable archival, restoration and malformed-file refusal against a real curated row. */
export async function exercisePortableArchive(page, curated, title, locale) {
  const amount = curated.getByRole("row").filter({ hasText: title }).first().getByRole("spinbutton").first();
  const expected = await amount.inputValue({ timeout: 10000 });
  assert.ok(Number(expected) > 0, "The portable archive needs a curated row");
  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 25000 }),
    transferCommand(page, "exportArtifactDocument"),
  ]);
  assert.match(download.suggestedFilename(), /\.semio-archive$/u);
  const chunks = [];
  for await (const chunk of await download.createReadStream()) chunks.push(chunk);
  const bytes = Buffer.concat(chunks);
  assert.ok(bytes.subarray(0, 16).includes(magic), "The portable archive lacks its file signature");

  await page.locator("body").click({ position: { x: 5, y: 5 } });
  await page.keyboard.press("ControlOrMeta+z");
  await amount.waitFor({ state: "detached", timeout: 10000 });

  const open = async (name, buffer) => {
    const [chooser] = await Promise.all([
      page.waitForEvent("filechooser", { timeout: 15000 }),
      transferCommand(page, "importArtifactDocument"),
    ]);
    await chooser.setFiles({ name, buffer, mimeType: "application/octet-stream" });
  };
  await open(download.suggestedFilename(), bytes);
  await page.locator('[data-notice-code="shell.documentTransfer.imported"]').first().waitFor({ timeout: 30000 });
  await amount.waitFor({ timeout: 10000 });
  assert.equal(await amount.inputValue(), expected);

  await open("invalid.semio-archive", Buffer.from("Not a Sourcing archive"));
  const refused = page.locator('[data-notice-code="shell.documentTransfer.import-unreadable"]').first();
  await refused.waitFor({ timeout: 15000 });
  assert.match(await refused.innerText(), locale.startsWith("de") ? /kein Dokumentarchiv/u : /not a document archive/u);
  assert.equal(await amount.inputValue(), expected);
  return { file: download.suggestedFilename(), bytes: bytes.length };
}
