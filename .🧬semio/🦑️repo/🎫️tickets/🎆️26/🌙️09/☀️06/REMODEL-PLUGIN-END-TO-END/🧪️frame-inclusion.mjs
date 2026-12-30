/** 🎚️ Edits the selected photo from its real Frames toolbar and checks the published gallery. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [origin, destination] = process.argv.slice(2);
const mobile = process.argv.includes("--mobile");
const out = resolve(destination);
await mkdir(out, { recursive: true });
const fixture = JSON.parse(await readFile(join(root, "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📷️capture/🪟️windows/🖼️frames/🧪️tests/🗂️sheet/🎚️photo-inclusion.json"), "utf8"));
const bundle = join(ticket, "🗑️generated/31-reconstructed-input/downloads");
const archive = join(bundle, (await readdir(bundle)).find(name => name.endsWith(".semio-archive")));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, expect } = createRequire(join(root, "package.json"))("@playwright/test");
const browser = await chromium.launch({ channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const viewport = mobile ? { width: 390, height: 844 } : { width: 1440, height: 900 };
const report = { viewport, steps: [], errors: [] };
let page;

try {
  for (const journey of mobile ? fixture.journeys.slice(0, 1) : fixture.journeys) {
    page = await browser.newPage({ viewport, locale: journey.locale, hasTouch: mobile, isMobile: mobile });
    page.on("pageerror", error => report.errors.push(error.message));
    page.on("console", event => { if (event.type() === "error") report.errors.push(event.text()); });
    await page.goto(origin);
    if (mobile) {
      await page.getByText("Reconstruct sample photos", { exact: true }).tap({ timeout: 60_000 });
    } else {
      await page.locator("[data-semio-sample-offer]").getByRole("button", { name: /^(Close|Schließen)$/ }).click({ timeout: 60_000 });
      await page.locator('[id="ui.menuBar.file"]').first().click();
      const [chooser] = await Promise.all([
        page.waitForEvent("filechooser"),
        page.locator('[id$="#editor.importArtifactDocument"]').first().click(),
      ]);
      await chooser.setFiles(archive);
    }
    const frames = page.locator('[id="framework.window.remodelingFrames"]');
    const gallery = frames.getByRole("region", { name: journey.gallery });
    const cards = gallery.getByRole("list").getByRole("button");
    const selected = cards.filter({ hasText: fixture.selected });
    const adjacent = cards.filter({ hasText: fixture.adjacent });
    const back = frames.getByRole("button", { name: journey.gallery, exact: true });
    const include = frames.getByRole("button", { name: journey.include, exact: true });
    const exclude = frames.getByRole("button", { name: journey.exclude, exact: true });
    await expect(page.locator('[data-semio-browser-documents="saved"]')).toBeVisible({ timeout: 120_000 });
    if (mobile && !(await gallery.isVisible())) await page.getByText("Frames", { exact: true }).first().tap();
    await expect(cards).toHaveCount(24, { timeout: 180_000 });
    const activate = locator => mobile ? locator.tap() : locator.click();
    if (mobile) await selected.tap();
    else await selected.press("Enter");
    await expect(back).toBeVisible();
    await expect(exclude).toBeEnabled();
    if (mobile) await exclude.tap();
    else await exclude.press("Enter");
    await expect(include).toBeEnabled();
    await activate(back);
    await expect(selected).toContainText(journey.excluded);
    await expect(adjacent).not.toContainText(journey.excluded);
    await activate(selected);
    await activate(include);
    await expect(exclude).toBeEnabled();
    await activate(back);
    await expect(selected).not.toContainText(journey.excluded);
    await expect(selected).toHaveAttribute("aria-current", "true");
    report.steps.push(`${journey.locale} excluded the selected photo and restored it from Frames`);
    await page.close();
  }
  assert.deepEqual(report.errors, []);
} catch (error) {
  report.failure = error.message;
  await page?.screenshot({ path: join(out, "failure.png") }).catch(() => {});
  throw error;
} finally {
  await writeFile(join(out, "report.json"), JSON.stringify(report, null, 2) + "\n");
  await browser.close();
}
