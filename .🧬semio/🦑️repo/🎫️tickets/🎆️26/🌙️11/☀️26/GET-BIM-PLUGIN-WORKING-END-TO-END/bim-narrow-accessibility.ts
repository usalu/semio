/** 📱 Narrow-viewport acceptance against a provenance-verified candidate hosted by the acceptance runner. */
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import vectors from "./bim-narrow-accessibility.vectors.json" with { type: "json" };
import { createDriver, launchEditorPage, type Language } from "./bim-editor-driver.ts";
import { CHECKS, chooseBim } from "./bim-acceptance-gaps.ts";

export type FocusAudit = Readonly<{scrollWidth: number; clientWidth: number; focused: boolean; visible: boolean; unobscured: boolean}>;
export const auditFocus = (row: FocusAudit) => row.scrollWidth <= row.clientWidth + 1 && row.focused && row.visible && row.unobscured;
export type PreviewAudit = Readonly<{scrollWidth: number; clientWidth: number; visible: boolean; unobscured: boolean}>;
export const auditPreview = (row: PreviewAudit) => row.scrollWidth <= row.clientWidth + 1 && row.visible && row.unobscured;
export const namedRole = (snapshot: string, role: string) => new RegExp(`^\\s*- ${role} \"[^\"]*\\S[^\"]*\"`, "u").test(snapshot);

async function focusAudit(page: any): Promise<FocusAudit> {
  return page.evaluate(() => {
    const e = document.activeElement as HTMLElement | null;
    const root = document.documentElement;
    if (!e || e === document.body) return {scrollWidth: root.scrollWidth, clientWidth: root.clientWidth, focused: false, visible: false, unobscured: false};
    const box = e.getBoundingClientRect(), style = getComputedStyle(e);
    const visible = box.width > 0 && box.height > 0 && box.left >= 0 && box.right <= innerWidth && box.top >= 0 && box.bottom <= innerHeight && e.matches(":focus-visible") && (style.outlineStyle !== "none" && parseFloat(style.outlineWidth) > 0 || style.boxShadow !== "none");
    const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    return {scrollWidth: root.scrollWidth, clientWidth: root.clientWidth, focused: true, visible, unobscured: !!hit && (e.contains(hit) || hit.contains(e))};
  });
}

async function previewAudit(element: any): Promise<PreviewAudit> {
  return element.evaluate((e: HTMLElement) => {
    const root = document.documentElement, box = e.getBoundingClientRect();
    let visible = box.width > 0 && box.height > 0 && box.left >= 0 && box.right <= innerWidth && box.top >= 0 && box.bottom <= innerHeight;
    for (let parent: HTMLElement | null = e; parent; parent = parent.parentElement) {
      const style = getComputedStyle(parent), rect = parent.getBoundingClientRect();
      if (style.display === "none" || style.visibility !== "visible" || Number(style.opacity) === 0 || parent.scrollWidth > parent.clientWidth + 1) visible = false;
      if (parent !== e && /hidden|clip|auto|scroll/u.test(style.overflowX) && (box.left < rect.left || box.right > rect.right)) visible = false;
      if (parent !== e && /hidden|clip|auto|scroll/u.test(style.overflowY) && (box.top < rect.top || box.bottom > rect.bottom)) visible = false;
    }
    const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    return {scrollWidth: root.scrollWidth, clientWidth: root.clientWidth, visible, unobscured: !!hit && (e.contains(hit) || hit.contains(e))};
  });
}

async function checkPreview(preview: any, text: {preview: string; schema: string; name: string; tool: string}): Promise<string> {
  const list = preview.locator("dl");
  for (const key of ["schema", "name", "tool"] as const) {
    const term = list.getByText(text[key], {exact: true});
    await term.waitFor({state: "visible", timeout: 60000});
    if (await term.count() !== 1 || await term.evaluate((e: Element) => e.tagName) !== "DT") throw new Error("Preview term is not a unique definition term: " + text[key]);
    const value = term.locator("xpath=following-sibling::*[1]");
    if (await value.count() !== 1 || await value.evaluate((e: Element) => e.tagName) !== "DD" || (await value.innerText()).trim() !== vectors.fixture.header[key]) throw new Error("Preview value differs from IFC header: " + key);
    for (const item of [term, value]) {
      await item.scrollIntoViewIfNeeded();
      if (!auditPreview(await previewAudit(item))) throw new Error("Preview field is clipped, obscured, or overflows: " + key);
    }
  }
  return preview.ariaSnapshot();
}

export async function focusPreviewFromRadio(page: any, preview: any, dialog: any): Promise<void> {
  await page.keyboard.press("Shift+Tab");
  if (!(await dialog.locator(":focus").count())) throw new Error("Focus escaped the dialog");
  if (!(await preview.evaluate((element: HTMLElement) => element === document.activeElement))) throw new Error("Keyboard did not reach preview");
  if (!auditFocus(await focusAudit(page))) throw new Error("Preview focus is obscured, has no visible focus, or the document overflows");
}

export async function tabUntil(page: any, target: any, within?: any): Promise<void> {
  for (let n = 0; n < vectors.maxTabs; n++) {
    await page.keyboard.press("Tab");
    if (within && !(await within.locator(":focus").count())) throw new Error("Tab escaped the open dialog");
    if (await target.evaluate((element: HTMLElement) => element === document.activeElement).catch(() => false)) {
      if (!auditFocus(await focusAudit(page))) throw new Error("Focused control is obscured, has no visible focus, or the document overflows");
      return;
    }
  }
  throw new Error("Control was not reachable by keyboard within the tab limit");
}

export async function runNarrowAccessibilityV1(input: {url: string; out: string; sourceRoot: string}): Promise<void> {
  if (!isAbsolute(input.sourceRoot) || !isAbsolute(input.out)) throw new Error("Absolute source and evidence roots are required");
  const url = new URL(input.url);
  if (!(["http:", "https:"].includes(url.protocol)) || url.pathname !== "/" || url.search || url.hash || url.username || url.password) throw new Error("A candidate origin is required");
  const fixture = resolve(input.sourceRoot, vectors.fixture.path), bytes = await readFile(fixture);
  if (createHash("sha256").update(bytes).digest("hex") !== vectors.fixture.sha256) throw new Error("IFC fixture differs from its reviewed pin");
  await mkdir(input.out, {recursive: true});
  const results: unknown[] = [];
  for (const language of vectors.languages as Language[]) {
    const {browser, page, errors} = await launchEditorPage(language);
    const driver = createDriver(page, url.origin, input.out, language);
    const text = vectors.texts[language];
    try {
      await page.setViewportSize(vectors.viewport);
      await page.goto(url.origin + "/", {waitUntil: "domcontentloaded", timeout: 120000});
      await driver.ready();
      const title = page.locator("[data-semio-document-name]").first();
      const initialTitle = (await title.count()) ? (await title.innerText()).trim() : "";
      const open = await driver.commandRow("openArtifactFile");
      if (!(await driver.visible(open))) throw new Error("Open file command is unavailable");
      if (!(await open.ariaSnapshot()).includes(text.open)) throw new Error("Open file command lacks its localized accessible name");
      await tabUntil(page, open);
      const choose = async () => {
        const [chooser] = await Promise.all([page.waitForEvent("filechooser", {timeout: 30000}), page.keyboard.press("Enter")]);
        await chooser.setFiles(fixture);
      };
      await choose();
      const dialog = page.getByRole("dialog", {name: text.dialog, exact: true}).first();
      await dialog.waitFor({state: "visible", timeout: 60000});
      const snapshot = await dialog.ariaSnapshot();
      if (!snapshot.trim()) throw new Error("Dialog accessibility tree is empty");
      const radios = dialog.getByRole("radio");
      if ((await radios.count()) < 2) throw new Error("Open with does not offer both editors");
      const radio = dialog.getByRole("radio", {name: /BIM/u}).first();
      if (!(await radio.count()) || !namedRole(await radio.ariaSnapshot(), "radio")) throw new Error("BIM radio has no accessible name");
      await tabUntil(page, radios.first(), dialog);
      const preview = dialog.getByRole("region", {name: text.preview, exact: true});
      await preview.waitFor({state: "visible", timeout: 60000});
      await focusPreviewFromRadio(page, preview, dialog);
      await page.screenshot({path: join(input.out, `narrow-${language}-preview-focus.png`)});
      await tabUntil(page, dialog.getByRole("button", {name: text.cancel, exact: true}), dialog);
      const previewTree = await checkPreview(preview, text);
      await writeFile(join(input.out, `narrow-${language}-preview.aria.txt`), previewTree + "\n");
      await page.screenshot({path: join(input.out, `narrow-${language}-dialog.png`)});
      await page.keyboard.press("Escape");
      await dialog.waitFor({state: "hidden", timeout: 10000});
      if (!(await open.evaluate((element: HTMLElement) => document.activeElement === element))) throw new Error("Escape did not return focus to Open file");
      await choose();
      await dialog.waitFor({state: "visible", timeout: 60000});
      await tabUntil(page, dialog.getByRole("radio").first(), dialog);
      await chooseBim(driver, dialog);
      await dialog.waitFor({state: "hidden", timeout: 30000});
      await driver.settle(10000);
      const importedTitle = (await title.count()) ? (await title.innerText()).trim() : "";
      if (!importedTitle || importedTitle === initialTitle) throw new Error("Import did not establish a distinguishable document");
      const counts = await driver.counts();
      if ((counts.wall ?? 0) !== vectors.fixture.expectedWalls) throw new Error("Imported fixture wall count differs from the reviewed snapshot");
      await driver.show("world");
      const worldFrame = driver.frame("world");
      const world = worldFrame.locator("[data-surface-id=\"bim.edit.world3d/world\"][role=group]").first();
      await world.waitFor({state: "visible", timeout: 30000});
      const worldName = (await world.getAttribute("aria-label") ?? "").trim();
      if (!worldName || !namedRole(await world.ariaSnapshot(), "group")) throw new Error("The 3D drawing surface has no accessible name");
      await tabUntil(page, world);
      const worldTree = await world.ariaSnapshot();
      await page.screenshot({path: join(input.out, `narrow-${language}-world.png`)});
      await writeFile(join(input.out, `narrow-${language}-world.aria.txt`), worldTree + "\n");
      const wall = CHECKS.find(row => row.id === "plan-keyboard-wall");
      if (!wall) throw new Error("Keyboard wall acceptance is missing");
      driver.begin();
      await wall.run(driver, {largeBytes: 1, waits: 240});
      if (driver.notes.length || errors.length) throw new Error([...driver.notes, ...errors].join("; "));
      await writeFile(join(input.out, `narrow-${language}-dialog.aria.txt`), snapshot + "\n");
      results.push({language, viewport: vectors.viewport, walls: counts.wall, status: "ok"});
    } catch (error) {
      await page.screenshot({path: join(input.out, `narrow-${language}-failure.png`)}).catch(() => undefined);
      throw error;
    } finally { await browser.close(); }
  }
  await writeFile(join(input.out, "narrow-accessibility.json"), JSON.stringify({version: 1, results}, null, 2) + "\n");
}

if (import.meta.main) {
  const env = process.env;
  if (env.BIM_LOCAL_SITE !== "1" || !/^[a-f0-9]{64}$/u.test(env.BIM_SMOKE_COMPONENT_SHA256 ?? "") || !isAbsolute(env.BIM_NATIVE_PROVENANCE ?? "")) throw new Error("Invoke only under the candidate-pinned acceptance runner");
  await runNarrowAccessibilityV1({url: env.BIM_SMOKE_URL ?? "", out: env.BIM_SMOKE_OUTPUT_DIR ?? "", sourceRoot: env.BIM_SOURCE_ROOT ?? ""});
}
