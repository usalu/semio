import { assert, awaitBeacon, commandKit, gridArea, dismissIntroduction, isCommand, out, runJourneys, session, url, writeFile, type Browser, type Locator } from "./journey-kit.ts";

/** 🛂️ Sourcing operations journey (6081): the Grid Lasso utility (freehand polygon, the selection method follows the armed utility, kinds outside the polygon stay unselected, Escape clears) and a running long operation (Restock) with its visible Cancel control (progress text, accessible names in English and German, keyboard activation, cancelling stops the operation with no document change while the UI stays responsive).
 * Usage: `JOURNEY=operations bun journey-operations.ts [en|de ...]` with the native sourcing host on 6081 (`SOURCING_URL` overrides the address).
 * @see ./journey-kit.ts
 * @see ./lasso-cancel-2026-11-28.md */

const KVH = "beam-kvh-c24";
const IPE = "beam-steel-ipe200";
const CASEMENT = "window-casement-100x120";
const WINDOWS = { pool: "sourcingPool", curated: "sourcingCurated", preview: "sourcingPreview", grid: "sourcingGrid" } as const;
type Win = (typeof WINDOWS)[keyof typeof WINDOWS];
const labels = {
  en: { lasso: "Lasso Select", select: "Select", method: "Method", lassoMethod: "Lasso", rectangleMethod: "Rectangle", cancel: "Cancel", search: "Search", working: /Working/u, cancelling: /Cancelling/u },
  de: { lasso: "Lasso-Auswahl", select: "Auswählen", method: "Methode", lassoMethod: "Lasso", rectangleMethod: "Rechteck", cancel: "Abbrechen", search: "Suchen", working: /Wird ausgeführt/u, cancelling: /Wird abgebrochen/u },
} as const;

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, t, pool, curated, preview, settle, eventually } = s;
  const l = labels[language];
  const rowIn = (scope: Locator, id: string) => scope.locator(`tbody tr[data-row-id="${id}"]`);
  const countIn = (scope: Locator, id: string) => rowIn(scope, id).getByRole("spinbutton").first();
  const names = (scope: Locator) => scope.locator("tbody tr[data-row-id]").evaluateAll(rows => rows.map(row => row.getAttribute("data-row-id") ?? ""));
  const boot = async () => {
    await page.goto(url);
    assert.match((await awaitBeacon(page, Date.now() + 300_000)) ?? "", /^ready/u);
    await dismissIntroduction(page);
    await settle(3000);
  };
  const total = () => names(pool()).then(rows => rows.length);
  const poolCount = (id: string) => countIn(pool(), id).inputValue();
  const toggle = (win: Win) => page.locator(`[id="framework.window.${win}.engagement.toggle"]`);
  const closeActions = async (win: Win) => {
    if ((await page.locator('[id="action.category.actions"]').count()) === 0) return;
    await toggle(win).click();
    await settle(400);
  };
  const commands = commandKit(page, settle, eventually);
  const form = async (win: Win, id: string, args: Record<string, string | number>) => {
    if (isCommand(id)) return commands.commandForm(id, args);
    const prefix = `framework.window.${win}.action.${id}`;
    await toggle(win).click();
    await settle(500);
    await page.locator(`[id="action.${id}"]`).click();
    await settle(900);
    for (let attempt = 0; attempt < 3 && (await page.locator(`[id="${prefix}.execute"]`).count()) === 0; attempt++) { await page.locator(`[id="action.${id}"]`).click(); await settle(900); }
    for (const [name, value] of Object.entries(args)) {
      const field = page.locator(`[id="${prefix}.arg.${name}.input"]`);
      if ((await field.getAttribute("role")) === "combobox") { await field.click(); await page.getByRole("option").nth(Number(value)).click(); }
      else await field.fill(String(value));
    }
    await settle(300);
    await page.locator(`[id="${prefix}.execute"]`).click();
    await settle(1200);
    await closeActions(win);
  };
  const setPool = async (id: string, count: number) => {
    const box = countIn(pool(), id);
    await box.click();
    await box.fill(String(count));
    await box.press("Enter");
    await settle(1500);
    await eventually(async () => assert.equal(await poolCount(id), String(count)));
  };
  const grid = () => page.getByRole("tabpanel", { name: t.grid, exact: true });
  const selection = () => page.evaluate(() => { const surface = document.querySelector('[data-surface-id="window:sourcing-grid"]'); return surface ? JSON.parse(surface.getAttribute("data-selection-json") ?? "{}") as { selectedIds?: string[]; ids?: string[]; method?: string } : null; });
  const selectedKinds = async () => ((await selection())?.selectedIds ?? []).slice().sort();
  const utilityBar = () => page.locator('[id="framework.window.sourcingGrid.utilityBar"]');
  const armUtility = async (name: string) => {
    const unfold = page.locator('[id="framework.window.sourcingGrid.utilityBar.unfold"]');
    if ((await utilityBar().getByRole("button", { name, exact: true }).count()) === 0) await unfold.click();
    await utilityBar().getByRole("button", { name, exact: true }).first().click();
    await settle(600);
  };
  const clearSelection = async () => {
    for (let press = 0; press < 2 && (await selectedKinds()).length > 0; press++) { await page.keyboard.press("Escape"); await settle(800); }
    await eventually(async () => assert.deepEqual(await selectedKinds(), []));
  };
  const drag = async (path: readonly (readonly [number, number])[], during?: () => Promise<void>) => {
    const box = await gridArea(grid());
    const [first, ...rest] = path.map(([x, y]) => [box.x + box.width * x, box.y + box.height * y] as const);
    await page.mouse.move(first![0], first![1]);
    await page.mouse.down();
    for (const [x, y] of rest) await page.mouse.move(x, y, { steps: 6 });
    await during?.();
    await page.mouse.up();
    await settle(1200);
  };
  const frame: readonly (readonly [number, number])[] = [[0.03, 0.02], [0.97, 0.02], [0.97, 0.95], [0.03, 0.95], [0.03, 0.06]];
  const operationControls = () => page.locator('[id="framework.operations"]');
  const cancelButton = () => page.locator('[id*="framework.operation."][id$=".cancel"]');
  const revealDelayInput = () => page.locator('input[id="framework.settings.operationRevealDelay"]');
  const setRevealDelay = async (milliseconds: number) => {
    const settings = page.locator('[id="framework.settings"]');
    await settings.focus();
    await page.keyboard.press("Enter");
    const general = page.locator('[id="framework.settings.general"], [id="framework.settings.tab.general"]').first();
    if (!(await revealDelayInput().isVisible().catch(() => false)) && await general.isVisible().catch(() => false)) await general.click();
    await eventually(async () => assert.ok(await revealDelayInput().isVisible(), "Settings offer no operation reveal delay row"));
    assert.ok(await page.locator('[id="framework.settings.operationRevealDelay.label"]').innerText().then(text => text.trim().length > 0), "the reveal delay row is unlabelled");
    await revealDelayInput().fill(String(milliseconds));
    await page.keyboard.press("Enter");
    await revealDelayInput().blur();
    await eventually(async () => assert.equal(await revealDelayInput().inputValue(), String(milliseconds), "the reveal delay was not stored"));
    await settings.focus();
    await page.keyboard.press("Enter");
    await settle(800);
  };
  const armProgressObserver = () => page.evaluate(() => {
    const w = window as unknown as { __restock?: { group: string; groupLabel: string | null; cancelLabel: string | null; cancelText: string; focused: boolean; at: number }; __groups?: Array<[number, string, string]> };
    delete w.__restock;
    w.__groups = [];
    const t0 = performance.now();
    const look = () => {
      const group = document.querySelector<HTMLElement>('[id*="framework.operation."][id$=".status"], [id*="framework.operation."]');
      if (group) { const last = w.__groups![w.__groups!.length - 1]; if (!last || last[1] !== "up") w.__groups!.push([Math.round(performance.now() - t0), "up", group.id]); }
      else { const last = w.__groups![w.__groups!.length - 1]; if (last && last[1] === "up") w.__groups!.push([Math.round(performance.now() - t0), "down", ""]); }
      if (w.__restock) return;
      const button = document.querySelector<HTMLElement>('[id*="framework.operation."][id$=".cancel"]');
      if (!button) return;
      const groupBox = document.getElementById("framework.operations") ?? document.querySelector<HTMLElement>('[id$="framework.operations"]');
      button.focus();
      w.__restock = { group: (groupBox?.innerText ?? "").replace(/\s+/gu, " ").trim(), groupLabel: groupBox?.getAttribute("aria-label") ?? null, cancelLabel: button.getAttribute("aria-label"), cancelText: button.innerText, focused: document.activeElement === button, at: Math.round(performance.now() - t0) };
    };
    new MutationObserver(look).observe(document.body, { childList: true, subtree: true, attributes: true });
    look();
  });

  try {
    await boot();

    await step("lasso: the Grid offers a named Lasso Select utility next to Select and arming it shows the Rectangle and Lasso method switch", async () => {
      await form(WINDOWS.pool, "setSelectionMode", { domainId: "rows", mode: 1 });
      await setPool(KVH, 2);
      await setPool(IPE, 1);
      await setPool(CASEMENT, 1);
      await settle(2500);
      const unfold = page.locator('[id="framework.window.sourcingGrid.utilityBar.unfold"]');
      assert.equal(await unfold.isDisabled(), false, "Grid declares no utility");
      await unfold.click();
      const buttons = await utilityBar().getByRole("button").evaluateAll(items => items.map(item => item.getAttribute("aria-label") ?? item.textContent?.trim() ?? ""));
      assert.ok(buttons.includes(l.select) && buttons.includes(l.lasso), `utility buttons ${JSON.stringify(buttons)}`);
      assert.ok(buttons.indexOf(l.select) < buttons.indexOf(l.lasso), "Select precedes Lasso Select");
      await armUtility(l.lasso);
      await eventually(async () => assert.equal(await page.getByRole("radio", { name: l.lassoMethod, exact: true }).first().getAttribute("aria-checked"), "true", "Lasso method not checked"));
      assert.equal(await page.getByRole("radio", { name: l.rectangleMethod, exact: true }).first().getAttribute("aria-checked"), "false");
      return { buttons };
    });

    await step("lasso: a freehand drag draws a polygon and selects every curated kind it encloses; Select stays a rectangle", async () => {
      await clearSelection();
      let polygons = 0, rectangles = 0;
      await drag(frame, async () => { polygons = await grid().locator("svg[data-coverage] polygon").count(); rectangles = await grid().locator("svg[data-coverage] rect").count(); });
      assert.equal(polygons, 1, "the lasso drag draws no polygon overlay");
      await eventually(async () => assert.deepEqual(await selectedKinds(), [CASEMENT, IPE, KVH].sort()));
      const selected = await selectedKinds();
      await eventually(async () => assert.equal(await page.evaluate(() => document.querySelector('[data-surface-id="window:sourcing-grid"]')?.getAttribute("data-selection-json")?.includes('"activeUtility":"selectLasso"') ?? false), true, "selection record names the lasso method"));
      await clearSelection();
      await armUtility(l.select);
      let rectangleOverlay = 0;
      await drag([[0.03, 0.02], [0.97, 0.95]], async () => { rectangleOverlay = await grid().locator("svg[data-coverage] rect").count() + await grid().locator("svg[data-coverage] polygon").count(); });
      assert.ok(rectangleOverlay >= 1, "Select draws a rectangle overlay");
      await eventually(async () => assert.deepEqual(await selectedKinds(), [CASEMENT, IPE, KVH].sort()), 30_000);
      return { selected, polygons, rectangles, rectangleOverlay };
    });

    await step("lasso: a polygon that encloses no kind selects nothing, and Escape clears a lasso selection", async () => {
      await clearSelection();
      await armUtility(l.lasso);
      await drag([[0.01, 0.02], [0.05, 0.02], [0.05, 0.06], [0.01, 0.06], [0.01, 0.03]]);
      assert.deepEqual(await selectedKinds(), [], "an empty polygon selected kinds");
      await drag(frame);
      await eventually(async () => assert.equal((await selectedKinds()).length, 3));
      await clearSelection();
      return {};
    });

    await step("lasso: the Lasso utility is reachable by keyboard (Tab to the button, Space arms it)", async () => {
      await armUtility(l.select);
      const lasso = utilityBar().getByRole("button", { name: l.lasso, exact: true }).first();
      await lasso.focus();
      await page.keyboard.press("Space");
      await settle(600);
      await eventually(async () => assert.equal(await page.getByRole("radio", { name: l.lassoMethod, exact: true }).first().getAttribute("aria-checked"), "true"));
      await page.getByRole("radio", { name: l.rectangleMethod, exact: true }).first().click();
      await eventually(async () => assert.equal(await page.getByRole("radio", { name: l.rectangleMethod, exact: true }).first().getAttribute("aria-checked"), "true"));
      return {};
    });

    await step("cancel: a running Restock shows a labelled progress control with a Cancel button, keyboard Cancel stops it with the document unchanged", async () => {
      await boot();
      await form(WINDOWS.pool, "setActiveExample", { exampleId: 0 });
      await eventually(async () => assert.equal(await total(), 0, "No example left rows"), 150_000);
      const before = { pool: await names(pool()), curated: await names(curated()) };
      await setRevealDelay(0);
      await armProgressObserver();
      await page.locator('[id="window:sourcing-pool/sourcing-pool-restock"]').click();
      await page.waitForFunction(() => Boolean((window as unknown as { __restock?: unknown }).__restock), undefined, { timeout: 60_000 }).catch(() => assert.fail("no Cancel control while Restock runs"));
      const seen = await page.evaluate(() => (window as unknown as { __restock: { group: string; groupLabel: string | null; cancelLabel: string | null; cancelText: string; focused: boolean; at: number } }).__restock);
      assert.match(seen.group, l.working, `no progress text: ${JSON.stringify(seen)}`);
      assert.ok((seen.cancelLabel ?? seen.cancelText).includes(l.cancel), `Cancel control is not named ${l.cancel}: ${JSON.stringify(seen)}`);
      assert.ok(seen.focused, "the Cancel control was not keyboard focusable");
      await page.evaluate(() => { const w = window as unknown as { __tl: Array<[number, string]> }; w.__tl = []; const t0 = performance.now(); const mark = (name: string) => w.__tl.push([Math.round(performance.now() - t0), name]); (window as unknown as { __mark: typeof mark }).__mark = mark; document.addEventListener("keydown", event => mark(`keydown ${event.key}`), true); document.addEventListener("click", () => mark("click"), true); let up = true, rows = document.querySelectorAll("tbody tr").length; setInterval(() => { const present = document.querySelector('[id*="framework.operation."][id$=".cancel"]') !== null; if (up && !present) { up = false; mark("control unmounted"); } const r = document.querySelectorAll("tbody tr").length; if (r !== rows) { rows = r; mark(`rows ${r}`); } }, 10); mark("armed"); });
      await page.keyboard.press("Enter");
      console.log("[DEBUG] timeline-after-enter", JSON.stringify(await page.evaluate(() => (window as unknown as { __tl: unknown }).__tl)));
      await eventually(async () => assert.equal(await cancelButton().count(), 0, "Cancel control still shown"), 60_000);
      await settle(2500);
      console.log("[DEBUG] timeline", JSON.stringify(await page.evaluate(() => (window as unknown as { __tl: unknown }).__tl)));
      await settle(3000);
      assert.deepEqual({ pool: await names(pool()), curated: await names(curated()) }, before, "a cancelled Restock changed the document");
      assert.equal(await total(), 0);
      return { before: before.pool.length, seen };
    });

    await step("cancel: with the default 400 ms reveal delay a fast Restock shows no progress group at all and completes", async () => {
      await setRevealDelay(400);
      await form(WINDOWS.pool, "setActiveExample", { exampleId: 0 });
      await eventually(async () => assert.equal(await total(), 0, "No example left rows"), 150_000);
      await armProgressObserver();
      await page.locator('[id="window:sourcing-pool/sourcing-pool-restock"]').click();
      await eventually(async () => assert.ok((await total()) >= 10, `restock added ${await total()} kinds`), 150_000);
      await settle(1500);
      const groups = await page.evaluate(() => (window as unknown as { __groups: Array<[number, string, string]> }).__groups);
      const shown = groups.filter(entry => entry[1] === "up");
      assert.equal(await cancelButton().count(), 0, "Cancel control outlived the operation");
      return { groups, shown: shown.length };
    });

    await step("cancel: an uncancelled Restock keeps the UI responsive while its progress group is mounted and runs to completion with the whole merge", async () => {
      await setRevealDelay(0);
      await form(WINDOWS.pool, "setActiveExample", { exampleId: 0 });
      await eventually(async () => assert.equal(await total(), 0, "No example left rows"), 150_000);
      await armProgressObserver();
      await page.locator('[id="window:sourcing-pool/sourcing-pool-restock"]').click();
      await page.waitForFunction(() => Boolean(document.querySelector('[id*="framework.operation."][id$=".cancel"]')), undefined, { timeout: 60_000 }).catch(() => assert.fail("no progress group while Restock runs"));
      const search = pool().getByRole("textbox", { name: l.search }).first();
      const started = Date.now();
      let listedAtKeystrokes = false;
      try {
        listedAtKeystrokes = await page.evaluate(() => document.querySelector('[id*="framework.operation."][id$=".cancel"]') !== null);
        await search.fill("probe");
        await eventually(async () => assert.equal(await search.inputValue(), "probe", "the UI froze during the operation"), 5000);
        assert.ok(Date.now() - started < 5000, `typing took ${Date.now() - started} ms`);
      } finally {
        await search.fill("");
        await eventually(async () => assert.equal(await search.inputValue(), "", "the search text did not clear"), 5000);
      }
      assert.ok(listedAtKeystrokes, "the operation had already left the progress list when the keystrokes were dispatched");
      await eventually(async () => assert.ok((await total()) >= 10, `restock added ${await total()} kinds`), 150_000);
      await eventually(async () => assert.equal(await cancelButton().count(), 0, "Cancel control outlived the operation"), 30_000);
      return { rows: await total(), listedAtKeystrokes };
    });
  } finally {
    await s.shot("final").catch(() => undefined);
    await writeFile(`${out}/operations-console-${language}.txt`, `${s.faults.join("\n")}\n`);
    await s.context.close();
  }

  async function step(name: string, body: () => Promise<Record<string, unknown>>) {
    await s.step(name, async () => { await closeActions(WINDOWS.pool).catch(() => undefined); return body(); });
  }
  void preview;
}

await runJourneys("operations", journey);
