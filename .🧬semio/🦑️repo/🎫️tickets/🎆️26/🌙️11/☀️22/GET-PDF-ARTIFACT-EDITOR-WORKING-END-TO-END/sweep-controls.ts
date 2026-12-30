import type { Browser, Page } from "playwright";
import { consoleVerdict, fixture, runSteps, session, verdicts } from "./journey-kit.ts";

/** 🧭️ Sweep of the visible view controls of the PDF 1.7 pane in English and German: page box and steps, zoom, find as you type, click-to-place inserts, delete and the key chords, all reached by accessible name.
 * Usage: as `pdf-pane-journey.ts`. */
const names = {
  en: { previous: "Previous page", next: "Next page", page: /^Page number/u, zoomIn: "Zoom in", zoomOut: "Zoom out", fitPage: "Fit page", fitWidth: "Fit width", find: "Find in document", findNext: "Next match", of: "of", none: "No matches", one: "1 match", insertText: "Insert text", insertRectangle: "Insert rectangle", insertImage: "Insert image", insertPage: "Insert page", hint: "Escape cancels" },
  de: { previous: "Vorherige Seite", next: "Nächste Seite", page: /^Seitenzahl/u, zoomIn: "Vergrößern", zoomOut: "Verkleinern", fitPage: "Seite einpassen", fitWidth: "Breite einpassen", find: "Im Dokument suchen", findNext: "Nächster Treffer", of: "von", none: "Keine Treffer", one: "1 Treffer", insertText: "Text einfügen", insertRectangle: "Rechteck einfügen", insertImage: "Bild einfügen", insertPage: "Seite einfügen", hint: "Escape bricht ab" },
};
const shows = (page: Page, text: string) => page.waitForFunction(wanted => document.body.innerText.includes(wanted), text, { timeout: 20_000 }).then(() => true, () => false);
const holds = (page: Page, selector: ReturnType<Page["getByRole"]>, value: string) => selector.evaluate((element, wanted) => new Promise<boolean>(resolve => {
  const deadline = Date.now() + 20_000, look = () => (element as HTMLInputElement).value === wanted ? resolve(true) : Date.now() > deadline ? resolve(false) : requestAnimationFrame(look);
  look();
}), value);

async function controls(browser: Browser, language: "en" | "de") {
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", `controls-${language}`), name = names[language], { page } = pane;
  const button = (label: string) => page.getByRole("button", { name: label, exact: true }).first();
  const verdict = (step: string, pass: boolean, evidence: Record<string, unknown> = {}) => verdicts.push({ step: `controls-${language}: ${step}`, pass, evidence });
  const changed = async (act: () => Promise<unknown>) => {
    const before = JSON.stringify(await pane.canvasHash());
    await act();
    for (const deadline = Date.now() + 20_000; Date.now() < deadline; await page.waitForTimeout(250)) if (JSON.stringify(await pane.canvasHash()) !== before) return true;
    return false;
  };
  try {
    await pane.open(fixture);
    const marker = "Findable marker";
    await pane.insertText(marker, "2");
    const pageBox = page.getByRole("textbox", { name: name.page }).first();
    await pageBox.waitFor({ state: "visible", timeout: 30_000 });
    verdict("the page box shows page 1 and previous is disabled", await holds(page, pageBox, "1") && await button(name.previous).isDisabled());
    await button(name.next).press("Enter");
    verdict("next page by keyboard", await holds(page, pageBox, "2"));
    await button(name.previous).click();
    verdict("previous page", await holds(page, pageBox, "1"));
    await pageBox.fill("2");
    await pageBox.press("Enter");
    verdict("jump to a typed page", await holds(page, pageBox, "2") && await shows(page, `2 ${name.of} 2`));
    for (const label of [name.fitPage, name.zoomIn, name.zoomOut, name.fitWidth]) verdict(`${label} repaints the canvas`, await changed(() => button(label).press("Enter")));
    const find = page.getByRole("textbox", { name: name.find, exact: true }).first();
    await find.pressSequentially("zzqx", { delay: 20 });
    verdict("find keeps every typed character and reports no match", await holds(page, find, "zzqx") && await shows(page, name.none));
    const highlighted = await changed(async () => { await find.fill(""); await find.pressSequentially(marker, { delay: 20 }); });
    verdict("find highlights and counts while typing", highlighted && await holds(page, find, marker) && await shows(page, name.one));
    await button(name.previous).click();
    await button(name.findNext).press("Enter");
    verdict("next match scrolls to its page", await holds(page, pageBox, "2") && await shows(page, `1 ${name.of} 1`));
    await page.evaluate(() => (document.activeElement as HTMLElement).blur());
    await page.keyboard.press("PageUp");
    verdict("PageUp steps back", await holds(page, pageBox, "1"));
    await page.keyboard.press("PageDown");
    verdict("PageDown steps forward", await holds(page, pageBox, "2"));
    for (const chord of ["ControlOrMeta+Equal", "ControlOrMeta+Minus", "ControlOrMeta+Digit0"]) verdict(`${chord} repaints the canvas`, await changed(() => page.keyboard.press(chord)));
    const control = (label: string) => button(label).or(page.getByRole("switch", { name: label, exact: true })).or(page.getByRole("checkbox", { name: label, exact: true })).first();
    const hinted = (wanted: boolean) => page.waitForFunction(([text, present]) => document.body.innerText.includes(text as string) === present, [name.hint, wanted] as const, { timeout: 20_000 }).then(() => true, () => false);
    for (const label of [name.insertText, name.insertRectangle, name.insertImage]) {
      await control(label).press("Enter");
      const armed = await hinted(true);
      await page.keyboard.press("Escape");
      verdict(`${label} arms by keyboard and Escape cancels`, armed && await hinted(false));
    }
    await button(name.fitPage).press("Enter");
    const surface = await page.evaluate(() => [...document.querySelectorAll("canvas")].map(canvas => canvas.getBoundingClientRect()).sort((left, right) => right.width * right.height - left.width * left.height).map(box => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 }))[0]!);
    await control(name.insertRectangle).click();
    await hinted(true);
    verdict("a click on the page places the rectangle and disarms", await changed(() => page.mouse.click(surface.x, surface.y)) && await hinted(false));
    await page.mouse.click(surface.x, surface.y);
    await page.waitForTimeout(1_000);
    const selected = JSON.stringify(await pane.canvasHash());
    await find.press("Delete");
    await page.waitForTimeout(1_000);
    verdict("Delete in the find field leaves the page alone", JSON.stringify(await pane.canvasHash()) === selected);
    await page.evaluate(() => (document.activeElement as HTMLElement).blur());
    await page.mouse.click(surface.x, surface.y);
    await page.waitForTimeout(1_000);
    verdict("Delete removes the selected object", await changed(() => page.keyboard.press("Delete")));
    await control(name.insertPage).press("Enter");
    verdict("insert page adds a third page", await shows(page, `${name.of} 3`));
    await pane.shot(`controls-${language}`);
    consoleVerdict(`controls-${language}`, pane);
  } finally { await pane.context.close(); }
}

await runSteps(["controls-en", "controls-de"], { "controls-en": browser => controls(browser, "en"), "controls-de": browser => controls(browser, "de") });
