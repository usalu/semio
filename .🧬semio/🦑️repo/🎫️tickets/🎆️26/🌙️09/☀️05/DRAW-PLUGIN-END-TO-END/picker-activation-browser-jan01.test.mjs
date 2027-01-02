/** 🌐️ Tests the real input picker with and without a browser gesture. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { chromium, webkit } from "playwright";
import fixture from "./picker-activation-jan01.json" with { type: "json" };

import naturalFiles from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🧫️fixtures/🔣️.json" with { type: "json" };

const bundle = await readFile(process.argv[2], "utf8");
for (const engine of [chromium, webkit]) {
  test(`${engine.name()} settles blocked and offered file selections and accepts a click`, { timeout: 25000 }, async () => {
    const browser = await engine.launch({ timeout: 12000, ...(engine === chromium ? { channel: "chrome" } : {}) });
    try {
      const page = await browser.newPage();
      await page.addInitScript(({ bundle, fixture, pickerFilters }) => {
        window.addEventListener("DOMContentLoaded", async () => {
        const url = URL.createObjectURL(new Blob([bundle], { type: "text/javascript" }));
        const picker = await import(url);
        URL.revokeObjectURL(url);
        const names = files => files.map(file => file.name);
        window.initialActivation = navigator.userActivation.isActive;
        window.blockedPicker = Promise.race([
          picker.requestBrowserFileSelectionV1(fixture.accept).then(names),
          new Promise(resolve => setTimeout(() => resolve("pending"), 350)),
        ]);
        window.exerciseOfferedPicker = () => {
          picker.offerSelectedFilesV1([new File(["<svg/>"], fixture.name, { type: "image/svg+xml" })]);
          return picker.requestFileSelectionV1(fixture.accept).then(names);
        };
        const button = document.createElement("button");
        button.textContent = "Select";
        button.onclick = () => { window.selectedFiles = picker.requestBrowserFileSelectionV1(fixture.accept).then(names); };
        document.body.append(button);
        for (const [index, row] of pickerFilters.entries()) {
          const control = document.createElement("button");
          control.textContent = `Filter ${index}`;
          control.onclick = () => {
            const spec = { accept: row.declared.split(","), mediaType: row.mediaType, maximumBytes: 64 };
            window.selectedFiles = picker.requestBrowserFileSelectionV1(picker.naturalFilePickerAcceptV1(spec, row.requested)).then(names);
          };
          document.body.append(control);
        }
        }, { once: true });
      }, { bundle, fixture, pickerFilters: naturalFiles.pickerFilters });
      await page.goto("data:text/html,<meta charset=utf-8><title>Picker</title>");
      await page.getByRole("button", { name: "Select" }).waitFor();
      assert.equal(await page.evaluate(() => window.initialActivation), false);
      assert.deepEqual(await page.evaluate(() => window.blockedPicker), fixture.inactive);
      assert.deepEqual(await page.evaluate(() => window.exerciseOfferedPicker()), fixture.offered);
      const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 5000 }), page.getByRole("button", { name: "Select" }).click()]);
      await chooser.setFiles({ name: fixture.name, mimeType: "image/svg+xml", buffer: Buffer.from("<svg/>") });
      assert.deepEqual(await page.evaluate(() => window.selectedFiles), fixture.userSelected);
      for (const [index, row] of naturalFiles.pickerFilters.entries()) {
        const [picker] = await Promise.all([
          page.waitForEvent("filechooser", { timeout: 5000 }),
          page.getByRole("button", { name: `Filter ${index}`, exact: true }).click(),
        ]);
        assert.equal(await picker.element().getAttribute("accept"), row.expected, row.requested);
        await picker.setFiles([]);
        assert.deepEqual(await page.evaluate(() => window.selectedFiles), []);
      }
    } finally { await browser.close(); }
  });
}
