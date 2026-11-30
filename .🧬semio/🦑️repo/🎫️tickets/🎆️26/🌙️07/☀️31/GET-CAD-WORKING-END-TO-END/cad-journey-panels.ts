import { assert, boot, cad, panelNames, runJourneys, session, type Browser, type Page } from "./journey-kit.ts";

/** 🗂️ Cad panels journey (6020): Catalogue row adds an object, Inspection shows and edits a property, Window Options, Utilities, every localized Projection label, Settings language switch; English and German.
 * Usage: `bun cad-journey-panels.ts [en|de ...]`. Writes `cad-journey-panels.json` under `🗑️generated/journey`.
 * Sources: `📌️panels/{🛍️catalogue,🔍️inspection}/🦀️.rs`, `🪟️window-kits/🌍️world3d/🦀️.rs:246-351` (projection labels), `🌐️i18n/⚙️configuration/🟦️.ts` (Window Options, Utilities).
 * @see ./journey-kit.ts */

const inspection = {
  en: ["Label", "Typology", "Position", "Rotation", "Scale", "Hidden", "Locked"],
  de: ["Bezeichnung", "Typologie", "Position", "Drehung", "Skalierung", "Ausgeblendet", "Gesperrt"],
} as const;
const chrome = {
  en: { projection: "Projection", options: "Window Options", utilities: "Utilities", patch: "Patch Selection", language: "Language", other: "Deutsch" },
  de: { projection: "Projektion", options: "Fensteroptionen", utilities: "Hilfsmittel", patch: "Auswahl aktualisieren", language: "Sprache", other: "English" },
} as const;
const projection = {
  en: { group: "Projection", parallel: "Parallel", perspective: "Perspective", leaves: ["Orthographic", "Axonometric", "Isometric", "Dimetric", "Trimetric", "Oblique", "Cabinet", "Cavalier", "Military", "1-Point", "2-Point", "3-Point", "Curvilinear"] },
  de: { group: "Projektion", parallel: "Parallel", perspective: "Perspektive", leaves: ["Orthografisch", "Axonometrie", "Isometrie", "Dimetrie", "Trimetrie", "Schrägprojektion", "Kabinett", "Kavalier", "Militär", "1-Punkt", "2-Punkt", "3-Punkt", "Kurvilinear"] },
} as const;
const sun = { en: ["Sun", "Enabled", "Azimuth", "Elevation", "Intensity"], de: ["Sonne", "Aktiviert", "Azimut", "Höhe", "Intensität"] } as const;
const settings = { en: { tab: "Settings", from: /English/u, to: "Deutsch" }, de: { tab: "Einstellungen", from: /Deutsch/u, to: "English" } } as const;
const objectsCount = (text: string) => Number(/(?:Objects|Objekte): (\d+)/u.exec(text)?.[1] ?? Number.NaN);

const visibleText = (page: Page) => page.evaluate(() => document.body.innerText);
const has = (text: string, label: string) => text.toLowerCase().includes(label.toLowerCase());
const reveal = async (page: Page, name: string) => {
  const control = page.locator("[data-slot='window-pane-chrome-toggle']").filter({ hasText: new RegExp(`^${name}$`, "u") }).first().or(page.getByRole("button", { name, exact: true }).or(page.getByRole("tab", { name, exact: true })).or(page.getByRole("menuitem", { name, exact: true })).or(page.getByText(name, { exact: true }))).first();
  await control.click({ timeout: 15_000 });
  await page.waitForTimeout(800);
};

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, step, eventually, settle } = s;
  const c = cad(page), p = panelNames[language], k = chrome[language];
  try {
    await boot(s);
    await c.awaitDocumentLoaded();
    await c.openPanel(p.artifact);
    await eventually(async () => assert.ok(await c.treeCount() > 0, "tree empty"), 30_000);
    await step("Catalogue row adds an object: the new object is selected and Inspection shows its typology", async () => {
      await c.openPanel(p.catalogue);
      const rows = page.getByRole("treeitem");
      const label = (await rows.first().innerText()).replace(/\s+/gu, " ").trim();
      await rows.first().click();
      await settle(2500);
      await c.openPanel(p.inspection);
      await eventually(async () => {
        const text = await visibleText(page);
        assert.ok(has(text, `${label}`) && /(Typology|Typologie)/u.test(text), `Inspection does not show a selected ${label} object`);
      }, 15_000);
      return { clicked: label };
    });
    await step("Inspection lists every localized property row of the selected object", async () => {
      await c.openPanel(p.artifact);
      await eventually(async () => assert.ok(await c.objectItems().count() > 0, "no object rows"), 20_000);
      await c.objectItems().first().click();
      await settle(800);
      await c.openPanel(p.inspection);
      const text = await visibleText(page);
      const missing = inspection[language].filter(label => !text.includes(label));
      assert.deepEqual(missing, [], `missing inspection rows ${missing.join(",")}`);
      return { rows: inspection[language] };
    });
    await step("Inspection rows are read-only; a property is edited through Translate Selection and the Position row follows", async () => {
      await c.openPanel(p.artifact);
      await eventually(async () => assert.ok(await c.objectItems().count() > 0, `no object rows; items ${JSON.stringify((await c.treeItems().allInnerTexts()).slice(0, 4))}`), 20_000);
      await c.objectItems().first().click();
      await settle(800);
      await c.openPanel(p.inspection);
      assert.equal(await page.locator("input:visible, textarea:visible").count(), 0, "inspection unexpectedly has inputs");
      const before = await c.positionValue(language === "en" ? "Position" : "Position");
      await c.palette(language === "en" ? "Translate Selection" : "Auswahl verschieben");
      await settle(2500);
      const fields = page.locator("[data-slot='action-args'] input:visible, [role='dialog'] input:not([data-slot='command-input']):visible, input[type='number']:visible");
      assert.ok(await fields.count() >= 3, `Translate Selection opened ${await fields.count()} input fields (no argument form)`);
      await fields.nth(0).fill("1000");
      await page.keyboard.press("Enter");
      await settle(2000);
      const after = await c.positionValue("Position");
      assert.notEqual(after, before, "Position row did not change");
      return { before, after };
    });
    await step("Window Options opens and shows the localized Sun group", async () => {
      await reveal(page, k.options);
      const text = await visibleText(page);
      const missing = sun[language].filter(label => !has(text, label));
      assert.deepEqual(missing, [], `missing sun labels ${missing.join(",")}`);
      return { labels: sun[language] };
    });
    await step("Utilities opens and offers Dislocate", async () => {
      await reveal(page, k.utilities);
      const text = await visibleText(page);
      const dislocate = language === "en" ? "Dislocate" : "Versetzen";
      assert.ok(has(text, dislocate), `no ${dislocate} utility`);
      return { utility: dislocate };
    });
    await step("Projection chrome shows every label in the UI language and selecting a leaf flips its state", async () => {
      await reveal(page, k.projection);
      const t = projection[language];
      const text = await visibleText(page);
      const missing = [t.parallel, t.perspective, ...t.leaves].filter(label => !has(text, label));
      assert.deepEqual(missing, [], `projection labels not in ${language}: ${missing.join(",")}`);
      const row = (name: string) => page.getByText(name, { exact: true }).first();
      const state = (name: string) => row(name).evaluate(element => { const host = element.closest("[role='treeitem'],[role='button'],[role='radio'],button,li") ?? element; return `${host.className}|${host.getAttribute("aria-selected")}|${host.getAttribute("aria-pressed")}|${host.getAttribute("aria-checked")}|${host.getAttribute("data-state")}`; });
      const before = await state(t.leaves[2]);
      await row(t.leaves[2]).click({ timeout: 10_000, force: true });
      await settle(1000);
      const after = await state(t.leaves[2]);
      assert.notEqual(after, before, `selecting ${t.leaves[2]} did not change its row state`);
      return { labels: t.leaves.length, before, after };
    });
    await step("Settings language switch relocalizes the UI", async () => {
      const g = settings[language];
      await page.locator("[data-slot='panel-tab-button']").filter({ hasText: g.tab }).first().click({ timeout: 15_000 });
      await settle(2000);
      const control = page.locator("[role='combobox']").filter({ hasText: g.from }).first();
      await control.click({ timeout: 10_000 });
      await page.getByRole("option", { name: new RegExp(g.to, "iu") }).first().click({ timeout: 10_000 });
      await settle(5000);
      const lang = await page.evaluate(() => document.documentElement.lang);
      const expected = language === "en" ? "de" : "en";
      assert.ok(lang.startsWith(expected), `html lang ${lang}`);
      const other = language === "en" ? "Form" : "Shape";
      await eventually(async () => assert.ok((await visibleText(page)).includes(other), `${other} not shown after switch`), 15_000);
      return { lang };
    });
  } finally { await s.context.close(); }
}
await runJourneys("cad-journey-panels", journey);
