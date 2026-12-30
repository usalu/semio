import "./setup.ts";
import { readable } from "./report.ts";
import { assert, awaitBeacon, commandKit, dismissIntroduction, join, out, runJourneys, session, text, url, writeFile, type Browser, type Locator } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { tableRows } from "./ui.ts";
import { column as columnTexts, showModules } from "./table.ts";
import { forgetVisitor } from "./fresh-visitor.ts";
import { descriptions } from "./descriptions.ts";
import { follows, inOrder } from "./order.ts";
import { byId, catalogueSize, flatten, moduleLabel, pathLabels, stock, trees, type Row } from "./demo-stock.ts";

/** 🪟️ Sourcing surface journey (6081): viewer role and table, role switching, breadcrumbs, sorts, module and typology filters, examples, preview and grid, panes, window chrome, resizing, runtime language switch, command palette, accessible names and keyboard; English and German.
 * Usage: `JOURNEY=surfaces bun journey-surfaces.ts [en|de ...]` with the native sourcing host answering on 6081 (override with `SOURCING_URL`).
 * Writes screenshots and `surfaces.json` under `🗑️generated/journey`.
 * @see ./journey-kit.ts
 * @see ./🪟️surface-features.md */

type Language = "en" | "de";
const stockRows = stock;
const moduleOptions = [...trees.keys()];
const labels = {
  en: { viewer: "Viewer", editor: "Editor", table: "Table", example: "Example", noExample: "No example", demo: "Demo", language: "Language", german: "Deutsch", english: "English", preview: "Preview", previewSurface: "Object preview", poolTable: "Pool table", curatedTable: "Curated table", module: "Module", typology: "Typology", availability: "Availability", curatedColumn: "Curated", select: "Select", focus: "Focus", unfocus: "Unfocus", close: "Close", actions: "Actions", noData: "No data", instance: "Copies shown", projection: "Projection", options: "Window Options", utilities: "Utilities", name: "Name", count: "Count", setExample: "Set Active Example…", stock: "Restock From Catalogue", restock: "Restock From Catalogue", copy: "Copy", dragHint: "Drag to window", crumbReuse: "Designing with Existing Stock · Select", viewMode: "View", curationMode: "Curation", activeMode: "Active mode", execute: "Execute", noSelection: "No selection", increase: "Increase Curated", remove: "Remove", curate: "Curate", search: "Search", picture: "Picture", mass: "Mass", totalMass: "Total mass", lineBehind: "Line behind the grid", representative: "One copy only", representativeCount: "One copy with count" },
  de: { viewer: "Betrachter", editor: "Editor", table: "Tabelle", example: "Beispiel", noExample: "Kein Beispiel", demo: "Demo", language: "Sprache", german: "Deutsch", english: "English", preview: "Vorschau", previewSurface: "Objektvorschau", poolTable: "Pool-Tabelle", curatedTable: "Kuratierte Tabelle", module: "Modul", typology: "Typologie", availability: "Verfügbarkeit", curatedColumn: "Kuratiert", select: "Auswählen", focus: "Fokussieren", unfocus: "Fokus aufheben", close: "Schließen", actions: "Aktionen", noData: "Keine Daten", instance: "Darstellung der Exemplare", projection: "Projektion", options: "Fensteroptionen", utilities: "Hilfsmittel", name: "Name", count: "Anzahl", setExample: "Aktives Beispiel festlegen…", stock: "Bestand aus Katalog auffüllen", restock: "Bestand aus Katalog auffüllen", copy: "Kopieren", dragHint: "Verschieben", crumbReuse: "Entwerfen mit Bestand · Auswählen", viewMode: "Ansicht", curationMode: "Kuratierung", activeMode: "Aktiver Modus", execute: "Ausführen", noSelection: "Keine Auswahl", increase: "Erhöhen Kuratiert", remove: "Entfernen", curate: "Kuratieren", search: "Suchen", picture: "Bild", mass: "Masse", totalMass: "Gesamtmasse", lineBehind: "Linie hinter dem Raster", representative: "Nur ein Exemplar", representativeCount: "Ein Exemplar mit Anzahl" },
} as const;
const editorWindows = ["sourcing-pool", "sourcing-curated", "sourcing-preview", "sourcing-grid", "sourcing-details"];
const viewerWindows = ["sourcing-curated", "sourcing-grid", "framework.window.table", "sourcing-preview", "sourcing-details"];

async function journey(browser: Browser, language: Language) {
  const s = await session(browser, language);
  await s.page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  const { page, t, pool, curated, preview, rowIn, body, settle, eventually } = s;
  const names = (scope: Locator) => columnTexts(scope, t.name);
  await page.setViewportSize({ width: 1800, height: 3600 });
  const only = process.env.STEPS ? new RegExp(process.env.STEPS, "u") : undefined;
  const step: typeof s.step = async (title, run) => { if (only === undefined || only.test(title)) await readable(s.step, language)(title, run); };
  const l = labels[language];
  const name = (row: Row) => row[language];
  const moduleText = (row: Row) => moduleLabel(row.module, language);
  const typologyText = (path: string[]) => { const labelled = pathLabels(path, language); return (labelled.length > 1 ? labelled.slice(1) : labelled).join(" / "); };
  const allModules = { en: "All modules", de: "Alle Module" };
  const glulam = byId("wood-beams-gl24h-100x400"), kvh = byId("wood-slabs-clt-160-5s"), hea = byId("wood-slabs-ribbed-227"), ipe = byId("steel-profiles-ipe-200");
  const reuseLeft = byId("hexagonal-cut-concrete-forest-left"), reuseRight = byId("hexagonal-cut-concrete-forest-right");
  const windows = () => page.evaluate(() => [...document.querySelectorAll("[data-window-id]")].map(element => element.getAttribute("data-window-id") ?? ""));
  const button = (id: string) => page.locator(`[id="${id}"]`);
  const ready = async () => { assert.match((await awaitBeacon(page, Date.now() + 300_000)) ?? "", /^ready/u); await dismissIntroduction(page); await settle(3000); };
  const column = (scope: Locator, header: string) => columnTexts(scope, header);
  const monotone = (values: (string | number)[], sign: 1 | -1) => values.length > 1 && (values.every(value => typeof value === "number") ? values.every((value, index) => index === 0 || sign * (value - (values[index - 1] as number)) >= 0) : follows(values as string[], language, sign === -1));
  const moduleToggle = (module: string | null, locale: Language = language) => pool().getByRole("button", { name: module === null ? allModules[locale] : moduleLabel(module, locale), exact: true });
  const pressed = async (toggle: Locator, state: boolean) => eventually(async () => assert.equal(await toggle.getAttribute("aria-pressed"), String(state)), 15_000);
  const chooseModule = async (module: string | null, locale: Language = language) => {
    await showModules(page);
    await moduleToggle(null, locale).click();
    await pressed(moduleToggle(null, locale), true);
    if (module === null) return;
    await moduleToggle(module, locale).click();
    await pressed(moduleToggle(module, locale), true);
  };
  const typologySelect = () => pool().getByRole("combobox", { name: t.typology, exact: true });
  const chooseOption = async (trigger: Locator, pick: number | RegExp) => {
    await trigger.click();
    const option = typeof pick === "number" ? page.getByRole("option").nth(pick) : page.getByRole("option", { name: pick });
    const label = (await option.first().innerText()).trim();
    await option.first().click();
    await eventually(async () => assert.equal((await trigger.innerText()).trim(), label, "the select does not show the chosen option yet"), 15_000);
    return label;
  };
  const sortBothWays = async (th: Locator, read: () => Promise<(string | number)[]>, label: string) => {
    const directions: string[] = [];
    for (let click = 0; click < 2; click++) {
      await th.getByRole("button").click();
      await eventually(async () => {
        const direction = await th.getAttribute("aria-sort");
        assert.ok(direction === "ascending" || direction === "descending", `${label}: aria-sort ${direction}`);
        assert.ok(monotone(await read(), direction === "ascending" ? 1 : -1), `${label}: rows do not follow ${direction}: ${await read()}`);
        if (click === 1) assert.notEqual(direction, directions[0], `${label}: second click kept ${direction}`);
      }, 15_000);
      directions.push((await th.getAttribute("aria-sort")) ?? "");
    }
    return directions;
  };
  const switchRole = async (role: "editor" | "viewer", how: "click" | "shortcut" = "click") => {
    const want = role === "viewer" ? viewerWindows : editorWindows;
    if (how === "click") await button(`playground.navbar.roles.${role}`).click();
    else await page.keyboard.press(`ControlOrMeta+Alt+${role === "viewer" ? "v" : "e"}`);
    await eventually(async () => assert.deepEqual(await windows(), want, `after ${how} to ${role}: ${JSON.stringify(recent)}`), 120_000);
    await eventually(async () => assert.equal(await button(`playground.navbar.roles.${role}`).getAttribute("aria-pressed"), "true"), 15_000);
    if (how === "click") await eventually(async () => assert.ok(await pool().locator("table[aria-rowcount] tbody tr").count() > 0, `no pool rows after the switch to ${role}`), 15_000);
    await settle(1500);
  };
  const unnamed = async () => {
    const cdp = await page.context().newCDPSession(page);
    const { nodes } = await cdp.send("Accessibility.getFullAXTree") as { nodes: { role?: { value: string }; name?: { value: string }; ignored?: boolean; backendDOMNodeId?: number }[] };
    const roles = new Set(["button", "tab", "combobox", "spinbutton", "textbox", "checkbox", "switch", "menuitem", "columnheader", "option", "searchbox", "slider"]);
    const bad = nodes.filter(node => !node.ignored && node.role && roles.has(node.role.value) && !(node.name?.value ?? "").trim());
    const described = await Promise.all(bad.slice(0, 30).map(async node => cdp.send("DOM.describeNode", { backendNodeId: node.backendDOMNodeId }).then((answer: any) => `${node.role?.value}#${answer.node.attributes?.[answer.node.attributes.indexOf("id") + 1] ?? ""}<${answer.node.nodeName}>`).catch(() => `${node.role?.value}?`)));
    await cdp.detach();
    return described;
  };
  const increase = async (row: Row, times: number) => {
    for (let done = 0; done < times; done++) {
      const before = Number(await rowIn(pool(), name(row)).getByRole("spinbutton").first().inputValue());
      await rowIn(pool(), name(row)).getByRole("button", { name: `${t.increase}, ${name(row)}`, exact: true }).click();
      await eventually(async () => assert.equal(Number(await rowIn(pool(), name(row)).getByRole("spinbutton").first().inputValue()), before + 1));
    }
  };
  const clearCuration = async () => {
    for (let remaining = (await names(curated())).length; remaining > 0; remaining = (await names(curated())).length) {
      await curated().getByRole("button", { name: language === "en" ? /^Remove /u : / entfernen$/u }).first().click({ timeout: 15_000 });
      await eventually(async () => assert.ok((await names(curated())).length < remaining, `Remove left ${remaining} curated rows`), 30_000);
    }
  };
  const fresh = async () => { await forgetVisitor(page, new URL(url).origin); await page.goto(url); await ready(); };
  const resetPool = async () => {
    await chooseModule(null);
    await chooseOption(typologySelect(), 0);
    await eventually(async () => assert.equal((await names(pool())).length, stockRows.length));
  };
  const commands = commandKit(page, settle, eventually);
  const openActions = async (windowId: string) => { if (await button("action.category.actions").count() === 0) await button(`framework.window.${windowId}.engagement.toggle`).click(); await eventually(async () => assert.equal(await button("action.category.actions").count(), 1)); };
  const closeActions = async (windowId: string) => { if (await button("action.category.actions").count() > 0) await button(`framework.window.${windowId}.engagement.toggle`).click(); await settle(300); };
  const gridCanvas = () => page.locator('[data-window-id="sourcing-grid"] canvas, [id="sourcing-grid"] canvas').first();
  const canvasFingerprint = async () => {
    const png = await gridCanvas().screenshot();
    const { createHash } = await import("node:crypto");
    return { hash: createHash("md5").update(png).digest("hex"), bytes: png.length };
  };
  const openPalette = async () => { await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur()); await page.keyboard.press("ControlOrMeta+p"); await eventually(async () => assert.equal(await page.locator('[id$="ui.search.input"]').count(), 1)); };
  const crumbText = () => page.locator('[data-slot="app-name"]').innerText().then(text => text.replace(/\s+/gu, " ").trim());
  const chooseTerminology = async (index: number) => {
    await button("framework.settings").focus();
    await page.keyboard.press("Enter");
    await page.locator('button[id="framework.settings.terminology"]').click();
    const offered = (await page.getByRole("option").allInnerTexts()).map(text => text.trim());
    await page.getByRole("option").nth(index).click();
    await button("framework.settings").focus();
    await page.keyboard.press("Enter");
    await settle(800);
    return offered;
  };
  const viewerTable = () => pool().locator("table[aria-rowcount]").first();
  const recent: string[] = [];
  page.on("console", message => { if ((message.type() === "warning" || message.type() === "error") && !message.text().startsWith("[DEBUG]")) { recent.push(`${message.type()}: ${message.text().slice(0, 240)}`); if (recent.length > 6) recent.shift(); } });
  const meshRequests: string[] = [];
  page.on("response", response => { if (/\/mesh\/.*\.glb/iu.test(decodeURIComponent(response.url()))) meshRequests.push(`${response.status()} ${response.headers()["content-type"] ?? ""} ${decodeURIComponent(response.url()).split("/").pop()}`); });
  try {
    await page.goto(url);
    await ready();
    await step("boot without program/descriptor faults or page errors", async () => {
      assert.equal(s.faults.filter(line => line.startsWith("pageerror")).length, 0, s.faults.join("\n"));
      assert.deepEqual(await windows(), editorWindows);
      return { windows: await windows() };
    });
    await step("default layout puts Pool over Curated on the left and Preview beside Grid over Details on the right", async () => {
      const box = async (name: string) => (await page.getByRole("tabpanel", { name, exact: true }).boundingBox())!;
      const [p, c, v, d, g] = [await box(t.pool), await box(t.curated), await box(t.preview), await box(t.details), await box(t.grid)];
      for (const [label, rect] of [["Pool", p], ["Curated", c], ["Preview", v], ["Details", d], ["Grid", g]] as const) assert.ok(rect && rect.width > 100 && rect.height > 100, `${label} has no area: ${JSON.stringify(rect)}`);
      assert.ok(Math.abs(p.x - c.x) <= 2 && Math.abs(p.width - c.width) <= 2 && p.y + p.height <= c.y + 2, `Pool not above Curated in one column: ${JSON.stringify([p, c])}`);
      assert.ok(p.x + p.width <= v.x + 2 && v.x + v.width <= g.x + 2 && Math.abs(v.y - g.y) <= 2, `Preview and Grid do not share the upper right row: ${JSON.stringify([p, v, g])}`);
      assert.ok(Math.abs(d.x - v.x) <= 2 && Math.abs(d.x + d.width - g.x - g.width) <= 2 && v.y + v.height <= d.y + 2, `Details not below Preview and Grid: ${JSON.stringify([v, g, d])}`);
      return { p, c, v, d, g };
    });
    await step("breadcrumb, role chip and role buttons name app, surface and locale", async () => {
      const crumb = await page.locator('[data-slot="app-name"]').innerText();
      const chip = (await button("playground.navbar.roles.editor").getAttribute("aria-label")) ?? (await button("playground.navbar.roles.editor").innerText()).split(/[\n⌘⌃]/u)[0]!;
      assert.match(crumb, /semio.*sourcing.*curation/u);
      assert.equal(chip.trim(), l.editor);
      assert.equal(await button("playground.navbar.roles.editor").getAttribute("aria-pressed"), "true", "the active role is not pressed in the role switcher");
      assert.equal(await page.locator('[data-slot="surface-role-chip"]').count(), 0, "the role switcher and the role chip both name the role");
      const group = await button("playground.navbar.roles").getAttribute("aria-label");
      assert.ok(group, "role group has no accessible name");
      const buttons = await page.locator('[id^="playground.navbar.roles."]').allInnerTexts();
      assert.ok(buttons.some(text => text.startsWith(l.viewer)) && buttons.some(text => text.startsWith(l.editor)), `role buttons ${buttons}`);
      assert.equal(await button("playground.navbar.roles.editor").getAttribute("aria-keyshortcuts") !== null, true, "editor chord not published");
      assert.equal(await button("playground.navbar.roles.viewer").getAttribute("aria-keyshortcuts") !== null, true, "viewer chord not published");
      return { crumb, chip, group, buttons };
    });
    await step("terminology setting renames the app breadcrumb to the reuse wording and back", async () => {
      assert.equal(await crumbText(), "semio · sourcing · curation");
      let offered: string[] = [];
      try {
        offered = await chooseTerminology(1);
        await eventually(async () => assert.equal(await crumbText(), l.crumbReuse), 15_000);
      } finally {
        await chooseTerminology(0);
      }
      await eventually(async () => assert.equal(await crumbText(), "semio · sourcing · curation"), 15_000);
      return { offered, reuse: l.crumbReuse };
    });
    await step("every control of the editor surface has an accessible name", async () => {
      const bad = await unnamed();
      assert.deepEqual(bad, []);
      return { unnamed: bad };
    });
    await step("window labels, column headers and surface names are in the active language", async () => {
      for (const label of [t.pool, t.curated, t.preview, t.details, t.grid]) assert.ok((await body()).includes(label), `window label ${label}`);
      const poolHeaders = (await pool().locator("th").allInnerTexts()).map(text => text.trim());
      assert.deepEqual(poolHeaders, [l.picture, t.name, l.curatedColumn, t.availability, t.dimensions, l.mass, l.typology, l.module]);
      const curatedHeaders = (await curated().locator("th").allInnerTexts()).map(text => text.trim());
      assert.deepEqual(curatedHeaders, [l.picture, t.name, l.count, t.availability, l.mass, l.totalMass, l.actions]);
      assert.equal(await pool().getByRole("application", { name: l.poolTable, exact: true }).getAttribute("aria-label"), l.poolTable);
      assert.equal(await curated().getByRole("application", { name: l.curatedTable, exact: true }).getAttribute("aria-label"), l.curatedTable);
      return { poolHeaders, curatedHeaders };
    });
    await step("pool sorts by Name, Module and Availability in both directions with aria-sort", async () => {
      const evidence: Record<string, unknown> = {};
      for (const [header, numeric] of [[t.name, false], [l.module, false], [t.availability, true]] as const) {
        const read = async () => { const cells = await column(pool(), header); return numeric ? cells.map(Number) : cells; };
        evidence[header] = await sortBothWays(pool().getByRole("columnheader", { name: header, exact: true }), read, `pool ${header}`);
      }
      return evidence;
    });
    await step("each module toggle filters the pool to its module", async () => {
      await resetPool();
      const evidence: Record<string, unknown> = {};
      for (const module of moduleOptions) {
        const expected = stockRows.filter(row => row.module === module).map(name).sort();
        await chooseModule(module);
        await eventually(async () => assert.deepEqual((await names(pool())).sort(), expected, module));
        evidence[module] = expected.length;
      }
      await chooseModule(null);
      await eventually(async () => assert.equal((await names(pool())).length, stockRows.length));
      return evidence;
    });
    await step("several module toggles stay pressed together, combine with the sort and All clears them", async () => {
      await resetPool();
      const chosen = moduleOptions.slice(0, 3);
      const expected = (modules: string[]) => stockRows.filter(row => modules.includes(row.module)).map(name).sort();
      await showModules(page);
      for (const module of chosen) { await moduleToggle(module).click(); await pressed(moduleToggle(module), true); }
      await pressed(moduleToggle(null), false);
      await eventually(async () => assert.deepEqual((await names(pool())).sort(), expected(chosen)));
      await pool().getByRole("columnheader", { name: t.name, exact: true }).getByRole("button").click();
      await eventually(async () => assert.deepEqual((await names(pool())).sort(), expected(chosen), "sorting keeps the choice"));
      await moduleToggle(chosen[0]!).press("Enter");
      await pressed(moduleToggle(chosen[0]!), false);
      await eventually(async () => assert.deepEqual((await names(pool())).sort(), expected(chosen.slice(1))));
      await moduleToggle(null).click();
      await pressed(moduleToggle(null), true);
      for (const module of chosen) await pressed(moduleToggle(module), false);
      await eventually(async () => assert.equal((await names(pool())).length, stockRows.length));
      return { chosen };
    });
    await step("the module toggles carry the module names of the active language", async () => {
      await showModules(page);
      for (const module of [null, ...moduleOptions]) assert.equal(await moduleToggle(module).count(), 1, `${module ?? "All"} toggle`);
      return { modules: moduleOptions.length };
    });
    await step("every typology option of every module filters to its tree path and is labelled in the active language", async () => {
      await resetPool();
      const evidence: Record<string, unknown> = {};
      for (const module of moduleOptions) {
        await chooseModule(module);
        const paths = flatten(trees.get(module)!).slice(0, 31);
        await typologySelect().click();
        const options = (await page.getByRole("option").allInnerTexts()).map(text => text.trim());
        await page.keyboard.press("Escape");
        assert.deepEqual(options, [t.allTypologies, ...paths.map(path => pathLabels(path, language).at(-1))], module);
        for (const [index, path] of paths.entries()) {
          await chooseOption(typologySelect(), index + 1);
          const expected = stockRows.filter(row => row.module === module && path.every((segment, depth) => row.typology[depth] === segment));
          await eventually(async () => assert.deepEqual((await names(pool())).sort(), expected.map(name).sort(), path.join("/")));
        }
        await chooseOption(typologySelect(), 0);
        evidence[module] = paths.length;
      }
      await chooseModule(null);
      await eventually(async () => assert.equal((await names(pool())).length, stockRows.length));
      return evidence;
    });
    await step("filters combine: query, module, typology, minimum availability and sort apply together and clear independently", async () => {
      await resetPool();
      const query = "ipe";
      const search = pool().getByRole("textbox", { name: t.search, exact: true });
      const minimum = pool().getByRole("spinbutton", { name: t.minimum, exact: true });
      const header = pool().getByRole("columnheader", { name: t.name, exact: true });
      const shown = () => names(pool());
      const expectRows = async (expected: string[], why: string) => eventually(async () => assert.deepEqual(await shown(), expected, why), 20_000);
      const steel = inOrder(stockRows.filter(row => row.module === "steel-profiles").map(name), language);
      const evidence: Record<string, unknown> = {};
      for (let click = 0; click < 3 && (await header.getAttribute("aria-sort")) !== "ascending"; click++) { await header.getByRole("button").click(); await settle(600); }
      await eventually(async () => assert.equal(await header.getAttribute("aria-sort"), "ascending"), 15_000);
      await search.fill(query);
      await eventually(async () => assert.deepEqual((await shown()).sort(), stockRows.filter(row => [row.en, name(row)].some(text => text.toLowerCase().includes(query))).map(name).sort(), "query alone"));
      await search.fill("");
      await chooseModule("steel-profiles");
      await chooseOption(typologySelect(), 1);
      await chooseModule(null);
      await expectRows(steel.slice(), "typology Steel profiles");
      evidence.queryAndTypology = steel;
      await minimum.fill("10"); await minimum.press("Enter");
      await expectRows([name(ipe)], "query, typology and minimum availability 10");
      evidence.withMinimum = [name(ipe)];
      await chooseModule("wood-slabs");
      await expectRows([], "module Wood slabs with typology Steel profiles intersect to nothing");
      await chooseModule(null);
      await expectRows([name(ipe)], "module cleared");
      await minimum.fill("0"); await minimum.press("Enter");
      await expectRows(steel, "minimum cleared keeps query and typology");
      await expectRows(steel, "sorted ascending with the filters");
      await header.getByRole("button").click();
      await eventually(async () => assert.equal(await header.getAttribute("aria-sort"), "descending"), 15_000);
      await expectRows(steel.slice().reverse(), "sorted descending with the filters");
      evidence.sorted = steel;
      await minimum.fill("10"); await minimum.press("Enter");
      await expectRows([name(ipe)], "minimum applied again under the sort");
      await search.fill("");
      await minimum.fill("0"); await minimum.press("Enter");
      await expectRows(steel.slice().reverse(), "query and minimum cleared, typology and sort remain");
      await chooseOption(typologySelect(), 0);
      await eventually(async () => {
        const rows = await shown();
        assert.equal(rows.length, stockRows.length, "all filters cleared");
        assert.deepEqual(rows, inOrder(rows, language, true), "sort survives clearing the filters");
      }, 20_000);
      assert.equal(await header.getAttribute("aria-sort"), "descending");
      assert.equal(await search.inputValue(), "");
      return evidence;
    });
    await step("stock names, module column and typology column are localized rows", async () => {
      const rows = await names(pool());
      assert.deepEqual(rows.sort(), stockRows.map(name).sort());
      assert.deepEqual((await column(pool(), l.module)).sort(), stockRows.map(moduleText).sort());
      assert.deepEqual((await column(pool(), l.typology)).sort(), stockRows.map(row => typologyText(row.typology)).sort());
      return { rows };
    });
    await step("curated sorts by Name, Availability and Count in both directions with aria-sort", async () => {
      await clearCuration();
      await increase(glulam, 3); await increase(kvh, 1); await increase(hea, 2);
      await eventually(async () => assert.equal((await names(curated())).length, 3));
      const evidence: Record<string, unknown> = {};
      const read = { [t.name]: async () => names(curated()), [t.availability]: async () => (await column(curated(), t.availability)).map(Number), [l.count]: async () => curated().locator("tbody tr").evaluateAll(rows => rows.map(row => Number((row.querySelector("input") as HTMLInputElement | null)?.value))) } as Record<string, () => Promise<(string | number)[]>>;
      for (const header of [t.name, t.availability, l.count]) evidence[header] = await sortBothWays(curated().getByRole("columnheader", { name: header, exact: true }), read[header], `curated ${header}`);
      return evidence;
    });
    await step("Increase in Curated adds one more and remove clears the row", async () => {
      await clearCuration();
      await increase(hea, 2);
      await rowIn(curated(), name(hea)).locator('[data-stepper-control="increment"]').click();
      await eventually(async () => assert.equal(await rowIn(curated(), name(hea)).locator("input").first().inputValue(), "3"));
      await clearCuration();
      return {};
    });
    await step("curated non-sortable Actions header keeps document order and offers no sort", async () => {
      await fresh();
      await clearCuration();
      await increase(hea, 1); await increase(glulam, 1); await increase(kvh, 1);
      await eventually(async () => assert.equal((await names(curated())).length, 3));
      const order = await names(curated());
      const headers = curated().getByRole("columnheader");
      const sortStates = async () => headers.evaluateAll(cells => cells.map(cell => cell.getAttribute("aria-sort")));
      const before = await sortStates();
      const actionsHeader = curated().getByRole("columnheader", { name: l.actions, exact: true });
      assert.equal(await actionsHeader.getByRole("button").count(), 0, "Actions header is sortable");
      assert.equal(await actionsHeader.getAttribute("aria-sort"), null);
      await actionsHeader.click();
      await actionsHeader.press("Enter");
      await settle(1500);
      assert.deepEqual(await names(curated()), order, "clicking Actions reordered the rows");
      assert.deepEqual(await sortStates(), before, "clicking Actions changed a sort state");
      const sorted = inOrder([name(glulam), name(hea), name(kvh)], language);
      await curated().getByRole("columnheader", { name: t.name, exact: true }).getByRole("button").click();
      await eventually(async () => {
        const direction = await curated().getByRole("columnheader", { name: t.name, exact: true }).getAttribute("aria-sort");
        assert.ok(direction === "ascending" || direction === "descending", `Name header announces ${direction}`);
        assert.deepEqual(await names(curated()), direction === "ascending" ? sorted : sorted.slice().reverse());
      }, 15_000);
      const afterSort = await names(curated());
      await actionsHeader.click();
      await settle(1500);
      assert.deepEqual(await names(curated()), afterSort, "clicking Actions dropped the active Name sort");
      await clearCuration();
      return { order, afterSort, before };
    });
    await step("empty example through the navbar selector and back to Demo", async () => {
      const selector = button("playground.navbar.fixture");
      await selector.click();
      const offered = (await page.getByRole("option").allInnerTexts()).map(text => text.trim());
      assert.deepEqual(offered, [l.noExample, l.demo]);
      await page.getByRole("option", { name: l.noExample, exact: true }).click();
      await eventually(async () => assert.equal((await names(pool())).length, 0, "empty example kept rows"), 30_000);
      await eventually(async () => assert.equal(await pool().locator("tbody tr").count() <= 1, true));
      await selector.click();
      await page.getByRole("option", { name: l.demo, exact: true }).click();
      await eventually(async () => assert.equal((await names(pool())).length, stockRows.length), 30_000);
      return { offered };
    });
    await step("empty example through Set Active Example and the registered examples", async () => {
      await commands.open("setActiveExample");
      const form = page.getByRole("combobox", { name: l.example, exact: true }).last();
      await form.click();
      const offered = (await page.getByRole("option").allInnerTexts()).map(text => text.trim());
      assert.deepEqual(offered, [l.noExample, l.demo], "Set Active Example must offer the navbar examples and no unregistered demo-session");
      await page.getByRole("option", { name: l.noExample, exact: true }).click();
      await page.getByRole("button", { name: l.execute, exact: true }).click();
      await eventually(async () => assert.equal((await names(pool())).length, 0, "empty example through the form kept rows"), 30_000);
      await form.click();
      await page.getByRole("option", { name: l.demo, exact: true }).click();
      await page.getByRole("button", { name: l.execute, exact: true }).click();
      await eventually(async () => assert.equal((await names(pool())).length, stockRows.length), 30_000);
      return { offered };
    });
    await step("preview shows the empty state, names its surface, follows a selection and clears on Escape", async () => {
      await clearCuration();
      assert.ok((await preview().innerText()).includes(l.noSelection), "no empty state");
      await increase(kvh, 1);
      await rowIn(curated(), name(kvh)).locator("td").nth(1).click();
      await eventually(async () => { assert.ok(!(await preview().innerText()).includes(l.noSelection), "still no selection"); assert.ok(await preview().locator("canvas").count() > 0, "no preview canvas"); }, 15_000);
      assert.equal(await preview().locator('[role="application"]').first().getAttribute("aria-label"), l.previewSurface);
      await page.keyboard.press("Escape");
      await eventually(async () => assert.ok((await preview().innerText()).includes(l.noSelection), "Escape did not clear the selection"), 15_000);
      return {};
    });
    await step("grid draws reuse GLB meshes and instance display options change the scene", async () => {
      await clearCuration();
      const empty = await canvasFingerprint();
      await pool().locator('[id$="/sourcing-pool-restock"]').click();
      await eventually(async () => assert.equal(await tableRows(pool()), catalogueSize, "restock does not list the whole catalogue"), 60_000);
      await chooseModule("reuse");
      await increase(reuseLeft, 1); await increase(reuseRight, 1);
      await chooseModule(null);
      await eventually(async () => assert.ok(meshRequests.some(request => request.startsWith("200") && /left\.glb/u.test(request)), `left glb not served: ${meshRequests}`), 30_000);
      await eventually(async () => assert.ok(meshRequests.some(request => request.startsWith("200") && /right\.glb/u.test(request)), `right glb not served: ${meshRequests}`), 30_000);
      assert.ok(meshRequests.every(request => !request.includes("text/html")), `glb answered as html: ${meshRequests}`);
      await settle(2500);
      const drawn = await canvasFingerprint();
      assert.notEqual(drawn.hash, empty.hash, "grid canvas unchanged after curating reuse stock");
      const evidence: Record<string, unknown> = { meshRequests, empty, drawn };
      await button("framework.window.sourcingGrid.measures.unfold").click();
      const display = button("sourcing-grid/sourcing-grid-window.instance-display");
      for (const option of [l.representative, l.representativeCount, l.lineBehind]) {
        await display.click();
        await page.getByRole("option", { name: option, exact: true }).click();
        await settle(2000);
        evidence[option] = (await canvasFingerprint()).hash;
      }
      assert.ok(new Set([evidence[l.representative], evidence[l.representativeCount]]).size === 2, "representative vs representative-with-count render alike");
      await button("framework.window.sourcingGrid.measures.unfold").click().catch(() => undefined);
      return evidence;
    });
    await fresh();
    await step("grid pick and shift-drag rectangle selection select curated instances and Preview follows", async () => {
      await clearCuration();
      await increase(ipe, 1); await increase(byId("windows-casement-timber"), 1);
      await settle(2500);
      const box = await gridCanvas().boundingBox();
      assert.ok(box, "no grid canvas");
      const selection = () => page.evaluate(() => { const surface = [...document.querySelectorAll("[data-selection-json]")].find(element => (element.getAttribute("data-surface-id") ?? "").endsWith(',"sourcing-grid"]')); return surface ? JSON.parse(surface.getAttribute("data-selection-json") ?? "{}").selectedIds ?? [] : null; });
      assert.deepEqual(await selection(), []);
      await page.keyboard.down("Shift");
      await page.mouse.move(box.x + box.width * 0.04, box.y + box.height * 0.1);
      await page.mouse.down();
      await page.mouse.move(box.x + box.width * 0.96, box.y + box.height * 0.92, { steps: 15 });
      await page.mouse.up();
      await page.keyboard.up("Shift");
      await eventually(async () => assert.ok(((await selection()) as string[]).length > 0, "shift-drag rectangle selected nothing"), 10_000);
      const selected = await selection();
      await eventually(async () => assert.ok(!(await preview().innerText()).includes(l.noSelection), "Preview did not follow the grid selection"), 15_000);
      return { selected };
    });
    await step("grid Select utility turns a plain drag into rectangle selection", async () => {
      await page.keyboard.press("Escape");
      const selection = () => page.evaluate(() => { const surface = [...document.querySelectorAll("[data-selection-json]")].find(element => (element.getAttribute("data-surface-id") ?? "").endsWith(',"sourcing-grid"]')); return surface ? JSON.parse(surface.getAttribute("data-selection-json") ?? "{}").selectedIds ?? [] : null; });
      await eventually(async () => assert.deepEqual(await selection(), []), 10_000);
      const unfold = button("framework.window.sourcingGrid.utilityBar.unfold");
      assert.equal(await unfold.isDisabled(), false, "Grid declares no utility");
      await unfold.click();
      await page.getByRole("button", { name: l.select, exact: true }).first().click();
      const box = (await gridCanvas().boundingBox())!;
      await page.mouse.move(box.x + box.width * 0.04, box.y + box.height * 0.1);
      await page.mouse.down();
      await page.mouse.move(box.x + box.width * 0.96, box.y + box.height * 0.92, { steps: 15 });
      await page.mouse.up();
      await eventually(async () => assert.ok(((await selection()) as string[]).length > 0, "plain drag with the Select utility selected nothing"), 10_000);
      return { selected: await selection() };
    });
    await step("projection pane lists the camera projections and switching one keeps the grid alive", async () => {
      await button("framework.worldOrbit.projection.sourcingGrid.pane.fold").click();
      const entries = (await page.evaluate(() => [...document.querySelectorAll('[id^="framework.worldOrbit.projection.sourcingGrid."]')].map(element => element.id))).filter(id => !id.endsWith(".disclosureLabel") && !id.endsWith("pane.fold"));
      for (const required of ["parallel", "orthographic", "axonometric", "perspective", "curvilinear"]) assert.ok(entries.includes(`framework.worldOrbit.projection.sourcingGrid.${required}`), `projection ${required} missing in ${entries}`);
      const before = (await canvasFingerprint()).hash;
      await button("framework.worldOrbit.projection.sourcingGrid.orthographic").click();
      await settle(2000);
      const after = (await canvasFingerprint()).hash;
      assert.notEqual(before, after, "orthographic projection did not change the grid");
      await button("framework.worldOrbit.projection.sourcingGrid.pane.fold").click().catch(() => undefined);
      return { entries };
    });
    await step("window options pane names the instance display select with three options", async () => {
      if (await button("sourcing-grid/sourcing-grid-window.instance-display").count() === 0) await button("framework.window.sourcingGrid.measures.unfold").click();
      const select = button("sourcing-grid/sourcing-grid-window.instance-display");
      await select.click();
      const options = (await page.getByRole("option").allInnerTexts()).map(text => text.trim());
      await page.keyboard.press("Escape");
      assert.deepEqual(options, [l.lineBehind, l.representative, l.representativeCount]);
      return { options };
    });
    await fresh();
    await step("window Focus, Unfocus and Close work with the mouse on every window, keyboard Close works, palette and Display drag reopen", async () => {
      const tab = (id: string) => page.locator(`[data-slot="mode-dock-tab"][data-window-id="${id}"]`);
      await clearCuration();
      const widthOf = async (name: string) => (await page.getByRole("tabpanel", { name, exact: true }).boundingBox())?.width ?? 0;
      const mouse = async (id: string, slot: "focus" | "close") => {
        await tab(id).hover();
        await tab(id).locator(`[data-slot="mode-dock-tab-${slot}"]`).click({ timeout: 10_000 });
      };
      const reopenByPalette = async (title: string, prefix: string) => {
        await openPalette();
        await page.locator('[id$="ui.search.input"]').fill(title);
        await page.getByRole("option", { name: title, exact: true }).first().click();
        await eventually(async () => assert.ok((await windows()).some(id => id.startsWith(prefix)), `palette did not reopen ${prefix}: ${await windows()}`), 15_000);
      };
      const reopenByDisplay = async (kind: string, prefix: string) => {
        if (await button(`framework.display.windows.${kind}.kind`).count() === 0) { await button("framework.category.display").click(); await button(`framework.display.windows.${kind}`).click(); }
        const box = (await button(`framework.display.windows.${kind}.kind`).locator('[data-drag-role="transfer"]').first().boundingBox())!;
        await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
        await page.mouse.down();
        await page.mouse.move(900, 500, { steps: 15 });
        await page.mouse.move(920, 520, { steps: 5 });
        await page.mouse.up();
        await eventually(async () => assert.ok((await windows()).some(id => id.startsWith(prefix)), `Display drag did not reopen ${prefix}: ${await windows()}`), 15_000);
        await button("framework.category.display").click().catch(() => undefined);
      };
      for (const [id, panel, kind] of [["sourcing-pool", t.pool, "sourcingPool"], ["sourcing-curated", t.curated, "sourcingCurated"], ["sourcing-preview", t.preview, "sourcingPreview"], ["sourcing-details", t.details, "sourcingDetails"], ["sourcing-grid", t.grid, "sourcingGrid"]] as const) {
        assert.equal(await tab(id).locator('[data-slot="mode-dock-tab-focus"]').getAttribute("aria-label"), l.focus);
        assert.equal(await tab(id).locator('[data-slot="mode-dock-tab-close"]').getAttribute("aria-label"), l.close);
        const before = await widthOf(panel);
        await mouse(id, "focus");
        await eventually(async () => assert.deepEqual(await windows(), [id]), 10_000);
        assert.ok(await widthOf(panel) > before + 100, `Focus did not enlarge ${id}`);
        assert.equal(await tab(id).locator('[data-slot="mode-dock-tab-focus"]').getAttribute("aria-label"), l.unfocus);
        await mouse(id, "focus");
        await eventually(async () => assert.deepEqual(await windows(), editorWindows), 10_000);
        void kind;
      }
      await mouse("sourcing-preview", "close");
      await eventually(async () => assert.deepEqual(await windows(), ["sourcing-pool", "sourcing-curated", "sourcing-grid", "sourcing-details"]), 10_000);
      await reopenByPalette(t.preview, "sourcing-preview");
      await mouse("sourcing-curated", "close");
      await eventually(async () => assert.ok(!(await windows()).includes("sourcing-curated")), 10_000);
      await reopenByPalette(t.curated, "sourcing-curated");
      await tab("sourcing-grid").locator('[data-slot="mode-dock-tab-close"]').focus();
      await page.keyboard.press("Enter");
      await eventually(async () => assert.ok(!(await windows()).includes("sourcing-grid"), "keyboard Close did not close Grid"), 10_000);
      await reopenByDisplay("sourcingGrid", "sourcing-grid");
      return { windows: await windows() };
    });
    await fresh();
    await step("utility bars are named and disabled when a window declares no utilities", async () => {
      const evidence: Record<string, unknown> = {};
      for (const id of ["sourcingPool", "sourcingCurated", "sourcingPreview", "sourcingDetails", "sourcingGrid"]) {
        const unfold = button(`framework.window.${id}.utilityBar.unfold`);
        assert.equal(await unfold.count(), 1, `${id} utility toggle missing`);
        assert.equal((await unfold.innerText()).trim(), l.utilities);
        evidence[id] = await unfold.isDisabled();
      }
      return evidence;
    });
    await step("window Actions panes list the window actions, the Command panel the sourcing commands and the History panel undo and redo", async () => {
      await openActions("sourcingCurated");
      const listed = (await page.evaluate(() => [...document.querySelectorAll('[id^="action."]')].map(element => element.id))).filter(id => !id.startsWith("action.category"));
      for (const required of ["action.setGridInstanceDisplay", "action.clearSelection", "action.selectAll"]) assert.ok(listed.includes(required), `${required} missing in ${listed}`);
      await closeActions("sourcingCurated");
      const commandRows = commands.list;
      const document_ = await commandRows("document");
      for (const required of ["setActiveExample", "stockFromCatalogue", "curationSetCount"]) assert.ok(document_.includes(required), `Command panel Document lacks ${required}: ${document_}`);
      const edit = await commandRows("edit");
      for (const required of ["copy", "cut", "paste"]) assert.ok(edit.includes(required), `Command panel Edit lacks ${required}: ${edit}`);
      assert.ok(!listed.some(id => ["action.copy", "action.cut", "action.paste"].includes(id)), `window Actions list the clipboard commands: ${listed}`);
      const transfer = await commandRows("transfer");
      for (const required of ["exportArtifactDocument", "importArtifactDocument"]) assert.ok(transfer.includes(required), `Command panel Transfer lacks ${required}: ${transfer}`);
      await button("framework.panel.history").click();
      const historyRows = async () => page.evaluate(() => [...document.querySelectorAll("[id^='panel:framework.panel.history/framework.history.']")].map(element => element.id.replace("panel:framework.panel.history/framework.history.", "")));
      await eventually(async () => { const ids = await historyRows(); for (const required of ["undo", "redo", "commitCheckpoint", "checkoutCheckpoint", "createAlternative"]) assert.ok(ids.includes(required), `History panel lacks ${required}: ${ids}`); });
      return { listed, document: document_, transfer };
    });
    await step("the moved commands and history actions are reachable by the keyboard and named in the active language", async () => {
      const named = {
        en: { curationSetCount: "Curation Set Count…", stockFromCatalogue: "Restock From Catalogue", setActiveExample: "Set Active Example…", exportArtifactDocument: "Export Document", importArtifactDocument: "Import Document…", saveArtifactFile: "Save File", openArtifactFile: "Open File…", undo: "Undo" },
        de: { curationSetCount: "Kuratierte Anzahl festlegen…", stockFromCatalogue: "Bestand aus Katalog auffüllen", setActiveExample: "Aktives Beispiel festlegen…", exportArtifactDocument: "Dokument exportieren", importArtifactDocument: "Dokument importieren…", saveArtifactFile: "Datei speichern", openArtifactFile: "Datei öffnen…", undo: "Rückgängig" },
      }[language];
      const evidence: Record<string, unknown> = {};
      for (const id of ["curationSetCount", "stockFromCatalogue", "setActiveExample", "exportArtifactDocument", "importArtifactDocument", "saveArtifactFile", "openArtifactFile"] as const) {
        const download = id === "exportArtifactDocument" || id === "saveArtifactFile" ? page.waitForEvent("download", { timeout: 20_000 }) : null;
        const chooser = id === "importArtifactDocument" || id === "openArtifactFile" ? page.waitForEvent("filechooser", { timeout: 20_000 }) : null;
        const reached = await commands.keyboardOpen(id);
        assert.ok(reached.name === named[id] || reached.name.startsWith(`${named[id]} `), `${id} accessible name ${reached.name}`);
        assert.equal(reached.role, "treeitem", `${id} role`);
        if (id === "curationSetCount" || id === "setActiveExample") await eventually(async () => assert.ok(await commands.execute(id).isVisible(), `Enter on ${id} did not stage its form`));
        await download;
        await chooser;
        evidence[id] = reached.name;
      }
      const stock = rowIn(pool(), name(kvh)).locator("input").first();
      const before = await stock.inputValue();
      await rowIn(pool(), name(kvh)).getByRole("button", { name: `${l.increase}, ${name(kvh)}`, exact: true }).click();
      await eventually(async () => assert.notEqual(await stock.inputValue(), before, "Increase did not change the count"));
      if (!(await button("panel:framework.panel.history/framework.history.undo").isVisible().catch(() => false))) await button("framework.panel.history").click();
      const undo = button("panel:framework.panel.history/framework.history.undo");
      await eventually(async () => assert.ok(await undo.isVisible(), "History undo row not visible"));
      await undo.focus();
      assert.equal((await undo.innerText()).trim(), named.undo, "undo accessible name");
      await page.keyboard.press("Enter");
      await eventually(async () => assert.equal(await stock.inputValue(), before, "keyboard Undo did not take the increase back"));
      return evidence;
    });
    await step("command palette finds and runs sourcing commands", async () => {
      await openPalette();
      await page.locator('[id$="ui.search.input"]').fill(language === "en" ? "stock" : "bestand");
      const hit = page.getByRole("option").filter({ hasText: l.stock }).first();
      await hit.waitFor({ timeout: 8000 });
      await page.keyboard.press("Escape");
      await openPalette();
      await page.locator('[id$="ui.search.input"]').fill(l.setExample.replace("…", ""));
      await page.getByRole("option").filter({ hasText: l.setExample }).first().click();
      await eventually(async () => assert.ok(await page.getByRole("button", { name: l.execute, exact: true }).count() > 0, "Set Active Example form did not open from the palette"));
      await page.getByRole("button", { name: l.execute, exact: true }).waitFor();
      await closeActions("sourcingCurated").catch(() => undefined);
      return {};
    });
    await step("Restock button, palette command, drag hint and action descriptions are localized", async () => {
      const restock = pool().locator('[id$="/sourcing-pool-restock"]');
      assert.equal((await restock.innerText()).trim(), l.restock);
      assert.equal(await restock.getAttribute("aria-label"), l.restock);
      const handle = rowIn(pool(), name(kvh)).locator('[data-drag-role="transfer"]').first();
      assert.equal(await handle.getAttribute("aria-label"), l.dragHint);
      await openPalette();
      await page.locator('[id$="ui.search.input"]').fill(language === "en" ? "stock" : "bestand");
      await page.getByRole("option", { name: l.stock, exact: true }).first().waitFor({ timeout: 8000 });
      const labelsListed = (await page.getByRole("option").allInnerTexts()).map(text => text.trim());
      assert.ok(labelsListed.some(text => text.startsWith(l.stock)), `palette labels ${labelsListed}`);
      const rowDescription = await page.getByRole("option", { name: l.stock, exact: true }).first().evaluate(row => row.getAttribute("aria-describedby")?.split(/\s+/u).map(id => document.getElementById(id)?.textContent?.trim() ?? "").join(" ") ?? null);
      assert.equal(rowDescription, descriptions.stockFromCatalogue[language], "palette row accessible description");
      await page.keyboard.press("Escape");
      const evidence: Record<string, unknown> = { restock: l.restock, labelsListed };
      const restockDescription = descriptions.stockFromCatalogue[language];
      assert.equal(await restock.getAttribute("title"), restockDescription, "Restock button tooltip is not the stockFromCatalogue description");
      const describedBy = await restock.getAttribute("aria-describedby");
      assert.ok(describedBy, "Restock button names no accessible description");
      assert.equal((await page.evaluate(id => document.getElementById(id)?.textContent?.trim(), describedBy)), restockDescription, "Restock accessible description");
      assert.notEqual(descriptions.stockFromCatalogue.en, descriptions.stockFromCatalogue.de, "description is not translated");
      for (const [id, query, label] of [["stockFromCatalogue", language === "en" ? "stock" : "bestand", l.stock], ["setActiveExample", l.setExample.replace("…", ""), l.setExample]] as const) {
        await openPalette();
        await page.locator('[id$="ui.search.input"]').fill(query);
        const option = page.getByRole("option").filter({ hasText: label }).first();
        await option.waitFor({ timeout: 8000 });
        const text = (await option.innerText()).replace(/\s+/gu, " ");
        assert.ok(text.includes(descriptions[id][language]), `palette row for ${id} does not show its ${language} description: ${text}`);
        evidence[`palette.${id}`] = text;
        await page.keyboard.press("Escape");
        await eventually(async () => assert.equal(await page.locator('[id$="ui.search.input"]').count(), 0));
      }
      await commands.list("document");
      for (const id of ["stockFromCatalogue", "setActiveExample"] as const) {
        const row = commands.row(id);
        if (!(await row.isVisible())) await commands.open(id === "setActiveExample" ? "curationSetCount" : "setActiveExample");
        await eventually(async () => assert.ok(await row.isVisible(), `Command row ${id} not listed`));
        const rowText = (await row.innerText()).replace(/\s+/gu, " ").trim(), rowName = id === "stockFromCatalogue" ? l.stock : l.setExample;
        assert.ok(rowText === rowName || rowText.startsWith(`${rowName} `), `Command row ${id} name ${rowText}`);
        assert.equal(rowText, `${rowName} ${descriptions[id][language]}`, `Command row ${id} shows its description as the row's secondary text, part of its accessible name`);
        evidence[`commands.${id}`] = rowText;
      }
      return evidence;
    });
    await step("dialogs and window events work from the keyboard", async () => {
      await openPalette();
      await page.keyboard.press("Escape");
      await eventually(async () => assert.equal(await page.locator('[id$="ui.search.input"]').count(), 0, "Escape did not dismiss the palette"));
      await openPalette();
      assert.equal(await page.evaluate(() => document.activeElement?.id.endsWith("ui.search.input") ?? false), true, "search input not focused on open");
      await page.keyboard.press("Escape");
      await rowIn(pool(), name(kvh)).locator("td").nth(1).click();
      await page.keyboard.press("ControlOrMeta+a");
      await page.keyboard.press("Escape");
      await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
      await page.keyboard.press("Tab");
      assert.ok(await page.evaluate(() => document.activeElement !== document.body), "Tab did not move focus into the surface");
      return {};
    });
    await step("layout survives desktop, tablet and mobile viewport widths without horizontal overflow", async () => {
      const evidence: Record<string, unknown> = {};
      for (const [label, width, height] of [["laptop", 1280, 800], ["tablet", 768, 1024], ["mobile", 390, 844], ["desktop", 1800, 3600]] as const) {
        await page.setViewportSize({ width, height });
        await settle(1800);
        const metrics = await page.evaluate(() => ({ scrollWidth: document.documentElement.scrollWidth, innerWidth: window.innerWidth, windows: [...document.querySelectorAll("[data-window-id]")].map(element => element.getAttribute("data-window-id")), roles: !!document.getElementById("playground.navbar.roles.viewer") }));
        assert.ok(metrics.scrollWidth <= metrics.innerWidth + 1, `${label}: horizontal overflow ${metrics.scrollWidth} > ${metrics.innerWidth}`);
        assert.ok(metrics.windows.length >= 1, `${label}: no window`);
        evidence[label] = metrics;
        await s.shot(`resize-${label}`).catch(() => undefined);
      }
      return evidence;
    });
    await step("split handle resizing changes the pool and curated widths", async () => {
      const pane = (name: string) => page.getByRole("tabpanel", { name, exact: true });
      const before = (await pane(t.pool).boundingBox())!;
      const edge = before.x + before.width;
      await page.mouse.move(edge + 1, before.y + before.height / 2);
      await page.mouse.down();
      await page.mouse.move(edge + 181, before.y + before.height / 2, { steps: 10 });
      await page.mouse.up();
      await settle(1200);
      const after = (await pane(t.pool).boundingBox())!;
      assert.ok(after.width > before.width + 80, `split handle did not widen Pool: ${before.width} -> ${after.width}`);
      return { before: before.width, after: after.width };
    });
    await fresh();
    await step("switching Editor to Viewer and back by click keeps the document", async () => {
      await clearCuration();
      await increase(glulam, 2);
      await switchRole("viewer");
      const viewerButton = button("playground.navbar.roles.viewer");
      const chip = (await viewerButton.getAttribute("aria-label")) ?? (await viewerButton.innerText()).split(/[\n⌘⌃]/u)[0]!;
      assert.equal(chip.trim(), l.viewer);
      assert.equal(await viewerButton.getAttribute("aria-pressed"), "true", "the viewer role is not pressed in the role switcher");
      assert.equal(await button("playground.navbar.roles.editor").getAttribute("aria-pressed"), "false");
      assert.equal(await button("playground.navbar.roles.viewer").locator('[data-icon="eye"]').count(), 1, "viewer role button has no eye icon");
      assert.ok(((await viewerButton.getAttribute("title")) ?? "").length > 10, "viewer role button names no read-only notice");
      assert.equal(await page.locator('[data-slot="surface-mode-chip"]').count(), 0, "the role switcher already names the active mode");
      await switchRole("editor");
      await eventually(async () => assert.equal(await rowIn(curated(), name(glulam)).locator("input").first().inputValue(), "2"));
      assert.equal(await button("playground.navbar.roles.editor").getAttribute("aria-pressed"), "true", "the editor role is not pressed again");
      return { chip };
    });
    await step("viewer table is read-only, localized and shows the curation", async () => {
      await switchRole("viewer");
      const table = viewerTable();
      const headers = (await pool().locator("th").allInnerTexts()).map(text => text.trim());
      assert.deepEqual(headers, [l.picture, t.name, l.curatedColumn, t.availability, t.dimensions, l.mass, l.typology, l.module]);
      const rows = await table.locator("tbody tr").evaluateAll(rows => rows.map(row => [...row.querySelectorAll("td")].map(cell => { const copy = cell.cloneNode(true) as Element; copy.querySelectorAll('[aria-hidden="true"]').forEach(hidden => hidden.remove()); return copy.textContent?.replace(/\s+/gu, " ").trim() ?? ""; })));
      assert.deepEqual(rows.map(row => row[1]).sort(), stockRows.map(name).sort());
      const glulamRow = rows.find(row => row[1] === name(glulam))!;
      assert.equal(glulamRow[7], moduleText(glulam));
      assert.equal(glulamRow[2].trim(), "2", "viewer table does not show the curated count");
      assert.equal(await page.locator("[role=spinbutton], [data-stepper-control]").count(), 0, "viewer offers a curating stepper");
      assert.equal(await page.getByRole("button", { name: new RegExp(`\\b(${l.increase}|${l.curate}|${l.remove})\\b`, "iu") }).count(), 0, "viewer offers curation edits");
      assert.ok(await page.locator('[id*="sourcing-filter-query"]').count() > 0, "viewer offers no pool search");
      const unnamedViewer = await unnamed();
      assert.deepEqual(unnamedViewer, []);
      assert.equal(await pool().getByRole("application", { name: l.poolTable, exact: true }).getAttribute("aria-label"), l.poolTable);
      assert.equal(await page.getByRole("tabpanel", { name: t.pool, exact: true }).count(), 1, "viewer tabpanel is not named Pool");
      return { headers, rows: rows.length, glulamRow };
    });
    await step("viewer Curated and Grid windows show the curation read-only", async () => {
      await switchRole("viewer");
      const panel = (title: string) => page.getByRole("tabpanel", { name: title, exact: true });
      const headers = (await panel(t.curated).locator("th").allInnerTexts()).map(text => text.trim());
      assert.deepEqual(headers, [l.picture, t.name, t.availability, l.count, l.mass, l.totalMass]);
      await eventually(async () => assert.deepEqual(await names(panel(t.curated)), [name(glulam)]), 30_000);
      assert.equal((await column(panel(t.curated), l.count))[0], "2", "viewer Curated does not show the curated count");
      assert.equal(await panel(t.curated).locator("[role=spinbutton], [data-stepper-control]").count(), 0, "viewer Curated offers a stepper");
      assert.equal(await panel(t.curated).getByRole("button", { name: new RegExp(`\\b(${l.increase}|${l.remove})\\b`, "iu") }).count(), 0, "viewer Curated offers curation edits");
      assert.ok(await panel(t.grid).locator("canvas").count() > 0, "viewer Grid draws no canvas");
      assert.deepEqual(await unnamed(), []);
      assert.deepEqual(await windows(), viewerWindows);
      const applications = await panel(t.curated).getByRole("application").evaluateAll(nodes => nodes.map(node => node.getAttribute("aria-label")));
      assert.deepEqual(applications, [l.curatedTable], "viewer Curated table is not named apart from the Pool table");
      return { headers };
    });
    await step("viewer pool searches, filters, sorts and clears in its own config, slash focuses the search, and the document stays as it was", async () => {
      await switchRole("viewer");
      const table = viewerTable();
      const field = page.locator('input[id*="sourcing-filter-query"]').first();
      const curatedCounts = async () => { const [shown, counts] = [await names(pool()), await column(pool(), l.curatedColumn)]; return Object.fromEntries(shown.map((row, index) => [row, counts[index]])); };
      const rowCount = () => table.locator("tbody tr").count();
      const faults = s.faults.length;
      const total = await rowCount();
      const counts = await curatedCounts();
      await field.fill(name(glulam));
      await eventually(async () => assert.ok((await rowCount()) < total && (await names(pool())).includes(name(glulam)), "the viewer search did not narrow the table"));
      await field.fill("");
      await eventually(async () => assert.equal(await rowCount(), total));
      const available = page.locator('[id*="sourcing-filter-only-available"]').first();
      await available.click();
      await pressed(available, true);
      await available.click();
      await pressed(available, false);
      const directions = await sortBothWays(table.locator("th", { hasText: t.name }).first(), () => names(pool()), "viewer name");
      await field.fill(name(glulam));
      await eventually(async () => assert.ok((await rowCount()) < total));
      await page.locator('[id*="sourcing-filter-clear"]').first().click();
      await eventually(async () => assert.equal(await rowCount(), total));
      assert.equal(await field.inputValue(), "", "clearing left the search text");
      await table.locator("tbody tr").first().focus();
      await page.keyboard.press("/");
      await eventually(async () => assert.ok(await field.evaluate(element => element === document.activeElement), "slash did not focus the viewer search"), 10_000);
      await page.keyboard.press("Escape");
      await eventually(async () => assert.ok(await page.evaluate(() => document.activeElement?.closest("table") != null), "Escape did not give the focus back to the table"), 10_000);
      assert.deepEqual(await curatedCounts(), counts, "the viewer changed the curated counts");
      assert.deepEqual(s.faults.slice(faults), [], "the viewer faulted");
      await switchRole("editor");
      await eventually(async () => assert.equal(await rowIn(curated(), name(glulam)).locator("input").first().inputValue(), "2", "the document changed under the viewer"));
      await switchRole("viewer");
      return { total, directions };
    });
    await step("viewer table sorts are not offered as edits and Escape keeps the document", async () => {
      const before = await viewerTable().locator("tbody tr").count();
      await page.keyboard.press("Escape");
      await page.keyboard.press("ControlOrMeta+z");
      await settle(800);
      assert.equal(await viewerTable().locator("tbody tr").count(), before);
      assert.deepEqual(await windows(), viewerWindows);
      return { before };
    });
    await step("viewer Copy is offered and mod+c on a viewer row changes neither the document nor the system clipboard", async () => {
      await switchRole("viewer");
      await page.evaluate(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
      const roleLines: string[] = [];
      page.on("console", (message) => { if (message.text().startsWith("[role]")) roleLines.push(message.text().slice(0, 600)); if (/silent units|more-work streak|command stalled|refused|typed-operation slots/.test(message.text())) traces.push(`${Date.now() % 1_000_000} ${message.text().slice(0, 7000)}`); });
      const traces: string[] = [];
      await page.evaluate(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
      await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
      const at = async (label: string) => console.log("AT", label, JSON.stringify(await windows()), await button("playground.navbar.roles.editor").getAttribute("aria-pressed"), await button("playground.navbar.roles.viewer").getAttribute("aria-pressed"));
      await s.context.grantPermissions(["clipboard-read", "clipboard-write"]);
      await at("1");
      await page.evaluate(() => navigator.clipboard.writeText("SENTINEL"));
      await at("2");
      await eventually(async () => assert.ok(await commands.list("edit").then(ids => ids.includes("copy")), "viewer Command panel Edit offers no Copy"));
      await at("3");
      assert.equal((await commands.row("copy").innerText()).split("\n")[0]!.trim(), l.copy);
      await at("4");
      const rows = async () => { const [shown, counts] = [await names(pool()), await column(pool(), l.curatedColumn)]; return shown.map((row, index) => `${row}:${counts[index]}`); };
      await at("5");
      const before = await rows();
      await at("6");
      const faultsBefore = s.faults.length;
      await at("7");
      await viewerTable().locator("tbody tr", { hasText: name(kvh) }).first().focus();
      await at("8");
      await page.keyboard.press("ControlOrMeta+c");
      await at("9");
      await settle(1500);
      await at("10");
      await commands.open("copy");
      await at("11");
      await settle(1500);
      await at("12");
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()), "SENTINEL", "viewer copy leaked into the system clipboard");
      await at("13");
      assert.deepEqual(await rows(), before, "viewer copy changed the table");
      await at("14");
      assert.deepEqual(await windows(), viewerWindows);
      await at("15");
      assert.deepEqual(s.faults.slice(faultsBefore), [], "viewer copy raised faults");
      await at("16");
      const look = () => page.evaluate(() => { const button = document.getElementById("playground.navbar.roles.editor")!; const box = button.getBoundingClientRect(); const top = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2); return JSON.stringify({ box: [box.x, box.y, box.width, box.height].map(Math.round), pressed: button.getAttribute("aria-pressed"), disabled: button.getAttribute("aria-disabled"), covered: button.contains(top) ? "no" : `${top?.tagName} ${top?.id} ${(top as HTMLElement)?.innerText?.slice(0, 80)}`, focus: document.activeElement?.id, dialogs: [...document.querySelectorAll('[role=dialog],[role=alertdialog]')].map(element => element.id), busy: [...document.querySelectorAll("[aria-busy=true]")].map(element => element.id) }); });
      for (const line of roleLines.splice(0).slice(-90)) console.log(line);
      console.log("LOOK before", await look());
      await button("playground.navbar.roles.editor").click();
      await settle(15_000);
      console.log("LOOK after", await look(), JSON.stringify(await windows()));
      for (const line of roleLines.splice(0)) console.log(line);
      await button("playground.navbar.roles.editor").click();
      await settle(15_000);
      console.log("LOOK after second click", await look(), JSON.stringify(await windows()));
      await writeFile(join(out, "copy-traces.txt"), traces.join("\n"));
      for (const line of roleLines.splice(0)) console.log(line);
      await switchRole("editor");
      await eventually(async () => assert.equal(await rowIn(curated(), name(glulam)).locator("input").first().inputValue(), "2", "document changed after viewer copy"));
      assert.deepEqual(await names(curated()), [name(glulam)]);
      return { rows: before.length };
    });
    await fresh();
    await step("keyboard shortcuts switch Editor to Viewer and back", async () => {
      await switchRole("viewer", "shortcut");
      await switchRole("editor", "shortcut");
      assert.deepEqual(await windows(), editorWindows);
      return {};
    });
    await step("four consecutive role round trips complete (each Editor retirement must succeed)", async () => {
      await fresh();
      const before = s.faults.filter(line => /original lifecycle receipt differs/u.test(line)).length;
      for (let trip = 0; trip < 4; trip++) { await switchRole("viewer"); await switchRole("editor"); }
      const after = s.faults.filter(line => /original lifecycle receipt differs/u.test(line)).length;
      assert.equal(after - before, 0, "Editor retirement logged the lifecycle receipt fault");
      return { trips: 4 };
    });
    await step("role switches log no page errors, no intake rejections and no failed role switch", async () => {
      assert.deepEqual(s.faults.filter(line => line.startsWith("pageerror") || /intake-rejected|no actor for instance|prior-outcome|role switch to/u.test(line)), []);
      return { faults: s.faults.length };
    });
    await fresh();
    await step("settings language switch flips every sourcing label at runtime and back", async () => {
      await clearCuration();
      const target = language === "en" ? "de" : "en";
      const flip = async (to: Language) => {
        await button("framework.settings").focus();
        await page.keyboard.press("Enter");
        await page.locator('button[id="framework.settings.language"]').click();
        await page.getByRole("option", { name: to === "de" ? "Deutsch" : "English", exact: true }).click();
        await eventually(async () => assert.ok((await body()).includes(labels[to].noSelection) || (await body()).includes(labels[to].noData), `UI did not flip to ${to}`), 15_000);
        await button("framework.settings").focus();
        await page.keyboard.press("Enter");
        await settle(1500);
      };
      await flip(target);
      const flipped: Record<string, unknown> = {};
      const inTarget = (row: Row) => row[target];
      await eventually(async () => assert.deepEqual((await names(pool())).sort(), stockRows.map(inTarget).sort(), "stock names did not follow the language"), 30_000);
      await eventually(async () => assert.deepEqual((await pool().locator("th").allInnerTexts()).map(text => text.replace(/\s*[↑↓]\s*$/u, "").trim()), [labels[target].picture, labels[target].name, labels[target].curatedColumn, labels[target].availability, text[target].dimensions, labels[target].mass, labels[target].typology, labels[target].module]), 30_000);
      await showModules(page);
      await eventually(async () => assert.equal(await moduleToggle(null, target).count(), 1), 30_000);
      await eventually(async () => assert.ok((await body()).includes(labels[target].noSelection)), 30_000);
      flipped.title = await page.title();
      await flip(language);
      await eventually(async () => assert.deepEqual((await names(pool())).sort(), stockRows.map(name).sort(), "stock names did not return"), 30_000);
      return flipped;
    });
    await step("demo session example directory is not offered as an example", async () => {
      await button("playground.navbar.fixture").click();
      const offered = (await page.getByRole("option").allInnerTexts()).map(text => text.trim());
      await page.keyboard.press("Escape");
      assert.ok(!offered.some(text => /session|sitzung/iu.test(text)), `demo-session offered: ${offered}`);
      return { offered };
    });
  } finally {
    await s.shot("final").catch(() => undefined);
    await writeFile(join(out, `console-surfaces-${language}.txt`), `${s.faults.join("\n")}\n`);
    await s.context.close();
  }
}

await runJourneys("copyprobe", journey);
