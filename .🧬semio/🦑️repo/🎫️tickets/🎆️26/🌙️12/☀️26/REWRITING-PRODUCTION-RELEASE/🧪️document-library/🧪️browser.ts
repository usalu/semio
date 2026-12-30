import { equal, ok } from "node:assert/strict";
import { mkdir, mkdtemp, rm, rmdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit } = await import("playwright");
const bundle = await Bun.build({ entrypoints: [fileURLToPath(new URL("./🟦️.tsx", import.meta.url))], target: "browser", format: "esm", minify: true, define: { "import.meta.vitest": "false" } });
if (!bundle.success) throw new AggregateError(bundle.logs, "Document Library fixture could not link");
const html = '<!doctype html><html lang="en"><meta charset="utf-8"><div id="root"></div><script type="module" src="/fixture.js"></script></html>';
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  return new URL(request.url).pathname === "/fixture.js" ? new Response(bundle.outputs[0], { headers: { "content-type": "text/javascript" } }) : new Response(html, { headers: { "content-type": "text/html" } });
} });
const generated = fileURLToPath(new URL("../🗑️generated", import.meta.url));
await mkdir(generated, { recursive: true });
const scratch = await mkdtemp(join(generated, "library-"));
const failures: unknown[] = [];
try {
  for (const [name, launcher] of Object.entries({ chromium, webkit })) {
    const profile = join(scratch, name);
    await mkdir(profile);
    let context: Awaited<ReturnType<typeof launcher.launchPersistentContext>> | undefined;
    try {
      context = await launcher.launchPersistentContext(profile, { headless: true, downloadsPath: scratch });
      const page = await context.newPage();
      page.setDefaultTimeout(4_000);
      const errors: string[] = [];
      page.on("pageerror", error => errors.push(error.message));
      await page.goto(server.url.href);
      const trigger = page.getByRole("button", { name: "Document library" });
      await trigger.waitFor();
      await page.evaluate(() => (window as unknown as { seed: (name: string) => Promise<void> }).seed("River"));
      await page.evaluate(() => { void (window as unknown as { resume: () => Promise<void> }).resume(); });
      await page.waitForFunction(() => {
        const progress = document.querySelector<HTMLProgressElement>("[data-semio-document-switch] progress");
        return progress?.value === 1 && progress.max === 4;
      });
      const stopOpening = page.locator("[data-semio-document-switch]").getByRole("button");
      await stopOpening.press("Escape");
      await page.waitForFunction(() => (window as unknown as { boot: { finished: boolean } }).boot.finished);
      equal(await page.evaluate(() => (window as unknown as { boot: { destroyed: number } }).boot.destroyed), 1);
      equal(await page.evaluate(() => (window as unknown as { boot: { reopened: boolean } }).boot.reopened), false);
      await trigger.focus();
      await trigger.press("Enter");
      const library = page.getByRole("dialog", { name: "Document library" });
      await library.getByRole("button", { name: "River", exact: true }).waitFor();
      await page.keyboard.press("Escape");
      await library.waitFor({ state: "hidden" });
      ok(await trigger.evaluate(element => element.ownerDocument.activeElement === element), "Closing the library restores the trigger focus");
      await page.evaluate(() => (window as unknown as { keepOpen: () => Promise<void> }).keepOpen());
      await page.getByRole("button", { name: "Current: River", exact: true }).click();
      await library.getByRole("textbox", { name: "Document name" }).fill("River delta");
      await library.getByRole("button", { name: "Rename", exact: true }).click();
      await library.getByRole("button", { name: "River delta", exact: true }).waitFor();
      await page.getByRole("button", { name: "Current: River delta", exact: true }).waitFor();
      await page.evaluate(() => (window as unknown as { closeEditor: () => Promise<void> }).closeEditor());
      await library.getByRole("button", { name: "Delete River delta" }).click();
      await library.getByRole("button", { name: "Cancel", exact: true }).click();
      await library.getByRole("button", { name: "River delta", exact: true }).waitFor();
      await library.getByRole("button", { name: "Delete River delta" }).click();
      await library.getByRole("button", { name: "Delete", exact: true }).click();
      await library.getByText("No documents saved in this library.").waitFor();
      await library.getByRole("button", { name: "Close", exact: true }).click();
      await page.getByRole("button", { name: "Deutsch" }).click();
      await page.getByRole("button", { name: "Dokumentbibliothek" }).click();
      await page.getByRole("dialog", { name: "Dokumentbibliothek" }).getByText("In dieser Bibliothek sind keine Dokumente gespeichert.").waitFor();
      equal(errors.length, 0, errors.join("\n"));
      console.log(JSON.stringify({ browser: name, focus: "restored", rename: "persisted", delete: "cancelled and confirmed", localized: true }));
    } catch (error) { failures.push(error); }
    finally { await context?.close(); }
  }
} finally {
  server.stop(true);
  await rm(scratch, { recursive: true, force: true });
  await rmdir(generated).catch(() => undefined);
}
if (failures.length) throw new AggregateError(failures, "Document Library browser verification failed");
