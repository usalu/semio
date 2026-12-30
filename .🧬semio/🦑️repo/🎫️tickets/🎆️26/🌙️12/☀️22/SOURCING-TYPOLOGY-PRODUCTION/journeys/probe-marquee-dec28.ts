import "./setup.ts";
import { readable } from "./report.ts";
import { createHash } from "node:crypto";
import { assert, awaitBeacon, catalogueSize, commandKit, gridArea, dismissIntroduction, isCommand, noticesSeen, out, recordNotices, runJourneys, session, stock, url, writeFile, type Browser, type Locator } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { tableRows } from "./ui.ts";
import { byId, moduleLabel, trees } from "./demo-stock.ts";
import { showModules } from "./table.ts";
import { gridSpot } from "./grid-spot.ts";
import { forgetVisitor } from "./fresh-visitor.ts";

/** ✏️ Sourcing curation editing journey (6081): selection (click, Escape, Select All, selection modes, granularity, shift/ctrl/alt merges, grid marquee, hover), clipboard (Copy, Cut, Paste with every anchor), typed and stepped counts, the Curate row action, the row More menu, Restock, Curation Set Count, Set Active Example, Grid Instance Display and the contributions lane; English and German.
 * Usage: `JOURNEY=editing bun journey-editing.ts [en|de ...]` with the native sourcing host on 6081.
 * @see ./journey-kit.ts
 * @see ./✂️editing-features.md */

const KVH = "wood-slabs-clt-160-5s";
const IPE = "wood-slabs-box-254";
const HEA = "wood-slabs-ribbed-227";
const GLULAM = "wood-beams-gl24h-100x400";
const CASEMENT = "windows-casement-timber";
const KVH_ID = KVH;
const MODULE_KINDS = stock.map(row => row.id);
const WINDOWS = { pool: "sourcingPool", curated: "sourcingCurated", preview: "sourcingPreview", grid: "sourcingGrid" } as const;
type Win = (typeof WINDOWS)[keyof typeof WINDOWS];

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, t, pool, curated, preview, settle, eventually } = s;
  const rowIn = (scope: Locator, id: string) => scope.locator(`tbody tr[data-row-id="${id}"]`);
  const countIn = (scope: Locator, id: string) => rowIn(scope, id).getByRole("spinbutton").first();
  const names = (scope: Locator) => scope.locator("tbody tr[data-row-id]").evaluateAll(rows => rows.map(row => row.getAttribute("data-row-id") ?? ""));
  await s.context.grantPermissions(["clipboard-read", "clipboard-write"]).catch(() => undefined);
  const boot = async () => {
    await page.goto(url);
    assert.match((await awaitBeacon(page, Date.now() + 300_000)) ?? "", /^ready/u);
    await dismissIntroduction(page);
    await settle(3000);
  };
  const total = () => tableRows(pool());
  const cell = (scope: Locator, name: string) => rowIn(scope, name).locator("td").nth(1);
  const active = (scope: Locator) => scope.locator('tbody tr[data-active="true"]').evaluateAll(rows => rows.map(row => row.getAttribute("data-row-id") ?? ""));
  const poolCount = (name: string) => countIn(pool(), name).inputValue();
  const curatedCount = (name: string) => countIn(curated(), name).inputValue().catch(() => "absent");
  const curatedNames = () => names(curated());
  const previewEmpty = async () => (await preview().innerText()).includes(t.noSelection);
  const toggle = (win: Win) => page.locator(`[id="framework.window.${win}.engagement.toggle"]`);
  let opened: Win = WINDOWS.pool;
  const closeAllActions = async () => {
    if ((await page.locator('[id="action.category.actions"]').count()) === 0) return;
    await toggle(opened).click();
    await settle(400);
  };
  const openActions = async (win: Win) => {
    await closeAllActions();
    opened = win;
    await toggle(win).click();
    await settle(500);
  };
  const closeActions = async (_win: Win) => closeAllActions();
  const only = process.env.STEPS ? new RegExp(process.env.STEPS, "u") : undefined;
  const step = (name: string, body: () => Promise<Record<string, unknown>>) => only && !only.test(name) ? Promise.resolve() : readable(s.step, language)(name, async () => { await closeAllActions(); return body(); });
  const commands = commandKit(page, settle, eventually);
  const act = async (win: Win, id: string) => {
    if (isCommand(id)) return commands.open(id);
    await openActions(win);
    await page.locator(`[id="action.${id}"]`).click();
    await settle(900);
  };
  const run = async (win: Win, id: string) => { await act(win, id); if (!isCommand(id)) await closeActions(win); await settle(600); };
  const form = async (win: Win, id: string, args: Record<string, string | number>) => {
    if (isCommand(id)) return commands.commandForm(id, args);
    const prefix = `framework.window.${win}.action.${id}`;
    await act(win, id);
    for (let attempt = 0; attempt < 3 && (await page.locator(`[id="${prefix}.execute"]`).count()) === 0; attempt++) { await page.locator(`[id="action.${id}"]`).click(); await settle(900); }
    for (const input of await page.locator(`input[id^="${prefix}.arg."][id$=".input"]`).all()) {
      const name = (await input.getAttribute("id"))!.slice(`${prefix}.arg.`.length, -".input".length);
      if (!(name in args)) await input.fill("");
    }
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
  const stepper = (scope: Locator, name: string, control: "increment" | "decrement") => rowIn(scope, name).locator(`[data-stepper-control="${control}"]`);
  const type = async (scope: Locator, name: string, text: string) => {
    const box = countIn(scope, name);
    await box.click();
    await box.fill(text);
    await box.press("Enter");
    await settle(1500);
  };
  const setPool = async (name: string, count: number) => {
    await type(pool(), name, String(count));
    await eventually(async () => assert.equal(await poolCount(name), String(count)));
  };
  const search = async (text: string) => { await pool().locator('input[id*="sourcing-filter-query"]').first().fill(text); await settle(600); };
  const grid = () => page.getByRole("tabpanel", { name: t.grid, exact: true });
  const canvasHash = async () => createHash("md5").update(await grid().locator("canvas").first().screenshot()).digest("hex");
  const fresh = async () => {
    await forgetVisitor(page, new URL(url).origin);
    await boot();
  };
  const sameSet = (left: string[], right: string[]) => assert.deepEqual([...left].sort(), [...right].sort());
  const clickRow = async (name: string, modifiers: ("Shift" | "ControlOrMeta" | "Alt")[] = []) => { await cell(pool(), name).click({ modifiers }); await settle(900); };

  try {
    await boot();

    await step("selection: a row click selects and paints the row, Escape clears", async () => {
      await clickRow(KVH);
      await eventually(async () => { sameSet(await active(pool()), [KVH]); assert.equal(await previewEmpty(), false, "Preview still empty"); });
      await page.keyboard.press("Escape");
      await eventually(async () => { assert.deepEqual(await active(pool()), []); assert.equal(await previewEmpty(), true); });
      return {};
    });

    await step("selection: Set Selection Mode… Single and Multiple, Select All, Clear Selection", async () => {
      await form(WINDOWS.pool, "setSelectionMode", { domainId: "rows", mode: 0 });
      await run(WINDOWS.pool, "selectAll");
      const every = await total();
      await eventually(async () => assert.equal((await active(pool())).length, every, "Select All selects every row of a domain that declares Multiple and switches it to Multiple"));
      const single = (await active(pool())).length;
      await run(WINDOWS.pool, "clearSelection");
      await clickRow(KVH);
      await clickRow(HEA, ["ControlOrMeta"]);
      await eventually(async () => sameSet(await active(pool()), [KVH, HEA]), 10_000).catch(error => { throw new Error(`the domain does not read Multiple after Select All: ${error}`); });
      await run(WINDOWS.pool, "clearSelection");
      await form(WINDOWS.pool, "setSelectionMode", { domainId: "rows", mode: 0 });
      await clickRow(KVH);
      await clickRow(IPE, ["Shift"]);
      await eventually(async () => sameSet(await active(pool()), [IPE]));
      await clickRow(HEA, ["ControlOrMeta"]);
      await eventually(async () => sameSet(await active(pool()), [HEA]));
      await run(WINDOWS.pool, "clearSelection");
      await eventually(async () => assert.deepEqual(await active(pool()), []));
      await form(WINDOWS.pool, "setSelectionMode", { domainId: "rows", mode: 1 });
      await run(WINDOWS.pool, "selectAll");
      const n = await total();
      await eventually(async () => assert.equal((await active(pool())).length, n, "Select All in Multiple mode"));
      await run(WINDOWS.pool, "clearSelection");
      await eventually(async () => assert.deepEqual(await active(pool()), []));
      return { single, rows: n };
    });

    await step("selection: Select All shortcut and Escape with the table focused", async () => {
      await clickRow(KVH);
      await page.keyboard.press("ControlOrMeta+a");
      const n = await total();
      await eventually(async () => assert.equal((await active(pool())).length, n, "mod+a selected all"));
      await page.keyboard.press("Escape");
      await eventually(async () => assert.deepEqual(await active(pool()), []));
      return {};
    });

    await step("selection: Set Granularity… accepts object and refuses an unknown granularity", async () => {
      await form(WINDOWS.pool, "setInteractionGranularity", { domainId: "rows", granularityId: "object" });
      await clickRow(IPE);
      await eventually(async () => sameSet(await active(pool()), [IPE]));
      await recordNotices(page);
      await form(WINDOWS.pool, "setInteractionGranularity", { domainId: "rows", granularityId: "no-such-granularity" });
      const refusal = language === "en" ? 'The selection domain does not offer the granularity "no-such-granularity".' : 'Die Auswahldomäne bietet die Granularität "no-such-granularity" nicht an.';
      await eventually(async () => assert.equal(((await noticesSeen(page))["interaction.granularity-undeclared"] ?? "").replace(/Close$|Schließen$/u, ""), refusal, "typed refusal notice"));
      await clickRow(HEA);
      await eventually(async () => sameSet(await active(pool()), [HEA]));
      return {};
    });

    await step("selection: shift range, ctrl invert and alt subtract in the Pool", async () => {
      await form(WINDOWS.pool, "setSelectionMode", { domainId: "rows", mode: 1 });
      await clickRow(KVH);
      await clickRow(HEA, ["Shift"]);
      await eventually(async () => sameSet(await active(pool()), [KVH, IPE, HEA]));
      await clickRow(CASEMENT, ["ControlOrMeta"]);
      await eventually(async () => sameSet(await active(pool()), [KVH, IPE, HEA, CASEMENT]));
      await clickRow(IPE, ["ControlOrMeta"]);
      await eventually(async () => sameSet(await active(pool()), [KVH, HEA, CASEMENT]));
      await clickRow(HEA, ["Alt"]);
      await eventually(async () => sameSet(await active(pool()), [KVH, CASEMENT]));
      return { selected: await active(pool()) };
    });

    await step("selection: the Pool selection is painted in Curated and in the Preview", async () => {
      await setPool(KVH, 2);
      await setPool(IPE, 1);
      await clickRow(KVH);
      await eventually(async () => { sameSet(await active(curated()), [KVH]); assert.equal(await previewEmpty(), false); });
      return {};
    });

    await step("selection: a Curated row click selects across Pool and Curated", async () => {
      await cell(curated(), IPE).click();
      await eventually(async () => { sameSet(await active(pool()), [IPE]); sameSet(await active(curated()), [IPE]); });
      await page.keyboard.press("Escape");
      return {};
    });

    await step("hover: the hovered Pool or Curated row paints the hover state, every other row and the unhovered tables stay plain", async () => {
      await setPool(KVH, 1);
      const bg = (scope: Locator, id: string) => rowIn(scope, id).evaluate(row => getComputedStyle(row).backgroundColor);
      const plain = "rgba(0, 0, 0, 0)";
      await page.mouse.move(5, 5);
      await eventually(async () => { assert.equal(await bg(pool(), KVH), plain); assert.equal(await bg(curated(), KVH), plain); });
      await cell(pool(), KVH).hover();
      await eventually(async () => assert.notEqual(await bg(pool(), KVH), plain, "hovered Pool row not painted"));
      await settle(800);
      const painted = await bg(pool(), KVH);
      assert.equal(await bg(pool(), IPE), plain, "unhovered Pool row painted");
      assert.equal(await bg(curated(), KVH), plain, "hover leaked into the Curated row");
      await cell(pool(), GLULAM).hover();
      await eventually(async () => { assert.equal(await bg(pool(), KVH), plain, "hover stayed on the left row"); assert.equal(await bg(pool(), GLULAM), painted); });
      await cell(curated(), KVH).hover();
      await eventually(async () => { assert.equal(await bg(curated(), KVH), painted); assert.equal(await bg(pool(), GLULAM), plain, "Pool row kept the hover"); });
      await page.mouse.move(5, 5);
      await eventually(async () => { assert.equal(await bg(curated(), KVH), plain); assert.equal(await bg(pool(), GLULAM), plain); });
      const gridHover = () => grid().locator("[data-selection-json]").first().getAttribute("data-selection-json").then(json => JSON.parse(json ?? "{}") as { hoverTarget?: { id: string } | null; hoveredIds?: string[] });
      await settle(1500);
      const idle = await canvasHash();
      assert.ok(!(await gridHover()).hoverTarget, "Grid hover not idle");
      await cell(pool(), KVH).hover();
      await eventually(async () => { const hover = await gridHover(); assert.equal(hover.hoverTarget?.id, KVH, "Pool hover did not reach the Grid"); assert.ok(hover.hoveredIds?.length && hover.hoveredIds.every(id => id === KVH || id.startsWith(`${KVH}#`)), `the hover lights other instances: ${hover.hoveredIds}`); });
      await settle(1500);
      const lit = await canvasHash();
      assert.notEqual(lit, idle, "Grid canvas does not highlight the hovered kind");
      await cell(pool(), GLULAM).hover();
      await eventually(async () => { const hover = await gridHover(); assert.equal(hover.hoverTarget?.id, GLULAM); assert.ok(!hover.hoveredIds?.length, "an uncurated kind lit a Grid instance"); });
      await page.mouse.move(5, 5);
      await eventually(async () => assert.ok(!(await gridHover()).hoverTarget, "Grid kept the hover after the pointer left"));
      await settle(1500);
      assert.equal(await canvasHash(), idle, "Grid highlight stayed after the hover ended");
      return { painted, idle, lit };
    });

    const marqueeTool = async () => {
      const utilities = page.locator('[id="framework.window.sourcingGrid.utilityBar"]');
      await page.locator('[id="framework.window.sourcingGrid.utilityBar.unfold"]').click();
      const select = utilities.getByRole("button").first();
      if ((await select.getAttribute("aria-pressed")) !== "true") await select.click();
      await eventually(async () => assert.equal(await select.getAttribute("aria-pressed"), "true", "the marquee tool is not armed"));
      await page.locator('[id="framework.window.sourcingGrid.utilityBar.fold"]').click();
      await settle(600);
    };
    type Mod = "Shift" | "ControlOrMeta";
    const marquee = async (modifiers: Mod[] = [], span: readonly [number, number] = [0, 1], between?: () => Promise<void>) => {
      const box = await gridArea(grid());
      for (const modifier of modifiers) await page.keyboard.down(modifier);
      await page.mouse.move(box.x + 30 + (box.width - 60) * span[0], box.y + 60);
      await page.mouse.down();
      await page.mouse.move(box.x + 30 + (box.width - 60) * span[1], box.y + box.height - 20, { steps: 14 });
      await between?.();
      await page.mouse.up();
      for (const modifier of modifiers) await page.keyboard.up(modifier);
      await settle(1200);
    };

    const around = async (kind: string) => {
      const spot = await gridSpot(page, grid(), rowIn(pool(), kind));
      return async () => {
        await page.mouse.move(spot.x + 8, spot.y + 8);
        await page.mouse.down();
        await page.mouse.move(spot.x - 8, spot.y - 8, { steps: 4 });
        await page.mouse.up();
        await settle(1200);
      };
    };

    await step("selection: Grid marquee selects the curated kinds inside it, shift adds, ctrl subtracts", async () => {
      await form(WINDOWS.pool, "setSelectionMode", { domainId: "rows", mode: 1 });
      await setPool(KVH, 2);
      await setPool(IPE, 1);
      const over = { [KVH]: await around(KVH), [IPE]: await around(IPE) };
      await run(WINDOWS.pool, "clearSelection");
      await marqueeTool();
      const expectSet = (expected: string[], why: string) => eventually(async () => sameSet(await active(pool()), expected), 10_000).catch(async error => { throw new Error(`${why}: ${error}`); });
      const drag = async (kind: string, modifiers: Mod[] = []) => {
        for (const modifier of modifiers) await page.keyboard.down(modifier);
        await over[kind]!();
        for (const modifier of modifiers) await page.keyboard.up(modifier);
      };
      await marquee([]);
      await expectSet([KVH, IPE], "marquee over both");
      await drag(IPE);
      await expectSet([IPE], "marquee over one kind replaces");
      await drag(KVH);
      await expectSet([KVH], "marquee over the other kind replaces");
      await drag(IPE, ["Shift"]);
      await expectSet([KVH, IPE], "shift adds");
      await drag(IPE, ["ControlOrMeta"]);
      await expectSet([KVH], "ctrl subtracts");
      await marquee(["Shift", "ControlOrMeta"]);
      await expectSet([IPE], "shift+ctrl inverts: the selected kind leaves, the unselected one joins");
      const seen = async (label: string) => console.log(label, JSON.stringify({ pool: await active(pool()), grid: await page.evaluate(() => [...document.querySelectorAll("[data-selection-json]")].filter(element => (element.getAttribute("data-surface-id") ?? "").includes("sourcing-grid")).map(element => element.getAttribute("data-selection-json"))) }));
      await page.evaluate(() => {
        const decode = (value: unknown, depth = 0): string => depth > 4 ? "" : ArrayBuffer.isView(value) ? new TextDecoder().decode(value as Uint8Array) : value instanceof ArrayBuffer ? new TextDecoder().decode(value) : typeof value === "string" ? value : value && typeof value === "object" ? Object.entries(value).map(([key, entry]) => `${key}=${decode(entry, depth + 1)}`).join(",") : String(value);
        for (const target of [Worker.prototype, MessagePort.prototype] as any[]) {
          const post = target.postMessage;
          target.postMessage = function (this: unknown, message: unknown, ...rest: unknown[]) { const text = decode(message); if (text.includes("interactionSelect")) console.log("SELECT", text.slice(Math.max(0, text.indexOf("interactionSelect") - 900), text.indexOf("interactionSelect") + 60).replace(/[^ -~]+/g, " ")); return post.call(this, message, ...rest); };
        }
      });
      page.on("console", message => { if (message.text().startsWith("SELECT")) console.log(message.text()); });
      await seen("before shift+ctrl drag");
      await drag(KVH, ["Shift", "ControlOrMeta"]);
      await seen("after shift+ctrl drag");
      await expectSet([KVH, IPE], "shift+ctrl over the unselected kind adds it");
      await seen("before clearing marquee");
      await marquee(["Shift", "ControlOrMeta"]);
      await settle(4000);
      await seen("after clearing marquee");
      await marquee(["Shift", "ControlOrMeta"]);
      await settle(4000);
      await seen("after a second one");
      await expectSet([], "shift+ctrl over every selected kind clears them");
      await run(WINDOWS.pool, "clearSelection");
      await eventually(async () => assert.deepEqual(await active(pool()), []));
      return {};
    });

    await step("window events: blur and captureLost in the middle of a Grid gesture end it without a trace", async () => {
      await form(WINDOWS.pool, "setSelectionMode", { domainId: "rows", mode: 1 });
      await run(WINDOWS.pool, "clearSelection");
      await setPool(HEA, 3);
      const paneEvents = () => page.evaluate(() => (window as unknown as { __paneEvents: { blur: number; captureLost: number } }).__paneEvents);
      await grid().evaluate(scope => {
        const pane = (scope.closest("[data-window-id]") as HTMLElement | null) ?? scope.parentElement!;
        const counts = { blur: 0, captureLost: 0 };
        (window as unknown as { __paneEvents: typeof counts }).__paneEvents = counts;
        pane.addEventListener("focusout", event => { if (!(event.relatedTarget instanceof Node && pane.contains(event.relatedTarget))) counts.blur++; }, true);
        pane.addEventListener("lostpointercapture", () => { counts.captureLost++; }, true);
        pane.setAttribute("data-journey-pane", "grid");
      });
      const gridPane = page.locator('[data-journey-pane="grid"]');
      assert.equal(await gridPane.count(), 1, "grid pane not found");
      const history = async () => { await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur()); };
      await history();
      await page.keyboard.press("ControlOrMeta+z");
      await eventually(async () => assert.equal(await poolCount(HEA), "0", "undo of the count edit"));
      await page.keyboard.press("ControlOrMeta+Shift+z");
      await eventually(async () => assert.equal(await poolCount(HEA), "3", "redo of the count edit"));
      const box = await gridArea(grid());
      const focusGrid = () => page.mouse.click(box.x + box.width / 2, box.y + 8);
      await focusGrid();
      await page.mouse.move(box.x + 30, box.y + 60);
      await page.mouse.down();
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 8 });
      await page.evaluate(() => (document.querySelector('[data-journey-pane="grid"] [tabindex], [data-journey-pane="grid"]') as HTMLElement).focus());
      await rowIn(pool(), HEA).focus();
      await page.mouse.up();
      await settle(1000);
      const afterBlur = await paneEvents();
      assert.ok(afterBlur.blur >= 1, `the pane saw no blur: ${JSON.stringify(afterBlur)}`);
      await page.mouse.move(box.x + 30, box.y + 60);
      await page.mouse.down();
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 8 });
      await page.evaluate(() => { const pane = document.querySelector('[data-journey-pane="grid"]') as HTMLElement; pane.setPointerCapture(1); pane.releasePointerCapture(1); });
      await page.mouse.up();
      await settle(1000);
      const afterLost = await paneEvents();
      assert.ok(afterLost.captureLost > afterBlur.captureLost, `the pane saw no lost capture: ${JSON.stringify(afterLost)}`);
      assert.equal(await poolCount(HEA), "3", "a window event changed the counts");
      await page.keyboard.press("Escape");
      await history();
      await page.keyboard.press("ControlOrMeta+z");
      await eventually(async () => assert.equal(await poolCount(HEA), "0", "a window event left an undo entry of its own"));
      await page.keyboard.press("ControlOrMeta+Shift+z");
      await eventually(async () => assert.equal(await poolCount(HEA), "3"));
      console.log("selection before re-arming:", JSON.stringify(await active(pool())));
      await page.locator('[id="framework.window.sourcingGrid.utilityBar.unfold"]').click();
      console.log("tool before re-arming, pressed:", await page.locator('[id="framework.window.sourcingGrid.utilityBar"]').getByRole("button").first().getAttribute("aria-pressed"));
      await page.locator('[id="framework.window.sourcingGrid.utilityBar.fold"]').click();
      await marqueeTool();
      await marquee();
      await eventually(async () => assert.ok((await active(pool())).length > 0, "Grid marquee dead after the window events"), 30_000);
      await page.keyboard.press("Escape");
      return { afterBlur, afterLost };
    });

    await step("window events: blur and a lost pointer capture abort an in-flight Grid marquee, nothing is picked or selected", async () => {
      await fresh();
      await form(WINDOWS.pool, "setSelectionMode", { domainId: "rows", mode: 1 });
      await setPool(HEA, 3);
      await marqueeTool();
      const box = await gridArea(grid());
      const drag = async (interrupt: () => Promise<void>) => {
        await page.mouse.move(box.x + 30, box.y + 60);
        await page.mouse.down();
        await page.mouse.move(box.x + box.width - 30, box.y + box.height - 20, { steps: 14 });
        await interrupt();
        await settle(500);
        await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 4 });
        await page.mouse.up();
        await settle(1200);
        assert.deepEqual(await active(pool()), [], "an interrupted marquee left a selection");
      };
      await drag(async () => { await rowIn(pool(), HEA).focus(); });
      await drag(async () => {
        const held = await grid().evaluate(scope => {
          const host = scope.querySelector("[data-selection-json]") as HTMLElement;
          const ids = [...Array(64).keys()].filter(id => host.hasPointerCapture(id));
          for (const id of ids) host.releasePointerCapture(id);
          return ids.length > 0;
        });
        assert.ok(held, "the marquee never took the pointer capture");
      });
      await marquee();
      await eventually(async () => assert.ok((await active(pool())).includes(HEA), "the next marquee is dead after the aborts"));
      await run(WINDOWS.pool, "clearSelection");
      return {};
    });

    await step("selection: Escape clears the selection with the Grid focused, the armed marquee tool ends first", async () => {
      await fresh();
      await form(WINDOWS.pool, "setSelectionMode", { domainId: "rows", mode: 1 });
      const focusGrid = () => grid().evaluate(scope => (scope.querySelector("canvas")!.closest("[tabindex]") as HTMLElement).focus());
      await clickRow(KVH);
      await eventually(async () => sameSet(await active(pool()), [KVH]));
      await marqueeTool();
      await focusGrid();
      await page.keyboard.press("Escape");
      await settle(1200);
      sameSet(await active(pool()), [KVH]);
      await focusGrid();
      await page.keyboard.press("Escape");
      await eventually(async () => assert.deepEqual(await active(pool()), [], "second Escape with the Grid focused"));
      await clickRow(KVH);
      await eventually(async () => sameSet(await active(pool()), [KVH]));
      await focusGrid();
      await page.keyboard.press("Escape");
      await eventually(async () => assert.deepEqual(await active(pool()), [], "Escape with the Grid focused and no tool armed"));
      return {};
    });

    await step("clipboard: Copy, Cut and Paste move curated counts, every anchor pastes alike", async () => {
      await setPool(KVH, 3);
      await clickRow(KVH);
      await run(WINDOWS.curated, "copy");
      await settle(800);
      await run(WINDOWS.curated, "cut");
      await eventually(async () => assert.ok(!(await curatedNames()).includes(KVH), "cut left the kind curated"));
      let expected = 0;
      for (let anchor = 0; anchor < 7; anchor++) {
        await form(WINDOWS.curated, "paste", { anchor });
        expected += 3;
        await eventually(async () => assert.equal(await curatedCount(KVH), String(expected), `paste with anchor ${anchor}`));
      }
      return { pasted: expected };
    });

    await step("clipboard: ControlOrMeta+c, +x and +v copy, cut and paste the selected row from the keyboard", async () => {
      await fresh();
      await setPool(KVH, 3);
      await clickRow(KVH);
      await page.keyboard.press("ControlOrMeta+c");
      await settle(800);
      assert.equal(await curatedCount(KVH), "3", "copy changed the curation");
      await page.keyboard.press("ControlOrMeta+x");
      await eventually(async () => { assert.equal(await curatedCount(KVH), "absent", "cut kept the kind curated"); assert.equal(await poolCount(KVH), "0"); });
      await page.keyboard.press("ControlOrMeta+v");
      await eventually(async () => assert.equal(await curatedCount(KVH), "3", "paste after cut"));
      await page.keyboard.press("ControlOrMeta+v");
      await eventually(async () => assert.equal(await curatedCount(KVH), "6", "second paste adds again"));
      await page.keyboard.press("Escape");
      await clickRow(GLULAM);
      await page.keyboard.press("ControlOrMeta+c");
      await settle(800);
      await page.keyboard.press("ControlOrMeta+v");
      await eventually(async () => assert.equal(await curatedCount(GLULAM), "1", "copying an uncurated row pastes one unit"));
      assert.equal(await curatedCount(KVH), "6", "paste of another row touched the first");
      return {};
    });

    await step("clipboard: copying an uncurated Pool row pastes one unit", async () => {
      await fresh();
      await clickRow(GLULAM);
      await run(WINDOWS.pool, "copy");
      await form(WINDOWS.pool, "paste", { anchor: 0 });
      await eventually(async () => assert.equal(await curatedCount(GLULAM), "1"));
      return {};
    });

    await step("counts: typed entry in the Pool commits, zero removes, negative and invalid are refused, a large entry clamps", async () => {
      await fresh();
      await setPool(KVH, 5);
      assert.equal(await curatedCount(KVH), "5");
      await type(pool(), KVH, "-3");
      await eventually(async () => assert.equal(await poolCount(KVH), "5"));
      await type(pool(), KVH, "abc");
      await eventually(async () => assert.equal(await poolCount(KVH), "5"));
      await type(pool(), KVH, "99999");
      await eventually(async () => assert.equal(await poolCount(KVH), String(byId(KVH).availability)));
      await type(pool(), KVH, "0");
      await eventually(async () => { assert.equal(await poolCount(KVH), "0"); assert.ok(!(await curatedNames()).includes(KVH)); });
      return {};
    });

    await step("counts: typed entry in Curated, Decrease and Increase buttons, bounds disable the buttons", async () => {
      await setPool(IPE, 2);
      await type(curated(), IPE, "4");
      await eventually(async () => assert.equal(await poolCount(IPE), "4"));
      await type(curated(), IPE, "-1");
      await eventually(async () => assert.equal(await curatedCount(IPE), "4"));
      await stepper(curated(), IPE, "decrement").click();
      await eventually(async () => assert.equal(await poolCount(IPE), "3"));
      await stepper(pool(), IPE, "decrement").click();
      await eventually(async () => assert.equal(await curatedCount(IPE), "2"));
      await stepper(pool(), IPE, "increment").click();
      await eventually(async () => assert.equal(await curatedCount(IPE), "3"));
      await setPool(HEA, byId(HEA).availability);
      await eventually(async () => assert.ok(await stepper(pool(), HEA, "increment").isDisabled(), "increment enabled at availability"));
      await type(curated(), IPE, "0");
      await eventually(async () => assert.ok(!(await curatedNames()).includes(IPE)));
      await eventually(async () => assert.ok(await stepper(pool(), IPE, "decrement").isDisabled(), "decrement enabled at zero"));
      return {};
    });

    await step("counts: Increase in Curated adds one until the availability is reached", async () => {
      const available = byId(HEA).availability;
      await setPool(HEA, available - 1);
      await stepper(curated(), HEA, "increment").click();
      await eventually(async () => assert.equal(await curatedCount(HEA), String(available)));
      await eventually(async () => assert.ok(await stepper(curated(), HEA, "increment").isDisabled(), "increment enabled at availability"));
      return { available };
    });

    await step("row More menu: opens, Curate, Curate One Less and Remove act on the row", async () => {
      const more = (scope: Locator, name: string) => rowIn(scope, name).locator("[data-context-menu-trigger]");
      const labels = language === "en" ? { more: "Curate", less: "Curate One Less", remove: "Remove" } : { more: "Kuratieren", less: "Eine weniger kuratieren", remove: "Entfernen" };
      const item = (label: string) => page.getByRole("menuitem", { name: label, exact: true });
      await setPool(KVH, 2);
      await more(pool(), KVH).click();
      await eventually(async () => assert.equal(await item(labels.more).count() + await item(labels.less).count() + await item(labels.remove).count(), 3, "menu items"));
      await item(labels.more).click();
      await eventually(async () => assert.equal(await curatedCount(KVH), "3"));
      await more(curated(), KVH).click();
      await item(labels.less).click();
      await eventually(async () => assert.equal(await poolCount(KVH), "2"));
      await more(pool(), KVH).click();
      await item(labels.remove).click();
      await eventually(async () => assert.ok(!(await curatedNames()).includes(KVH)));
      await more(pool(), KVH).click();
      await eventually(async () => assert.equal(await item(labels.less).count() + await item(labels.remove).count(), 0, "uncurated row offers only Curate"));
      await page.keyboard.press("Escape");
      return {};
    });

    await step("Stock From Catalogue: restocks an emptied catalogue from the installed modules, keeps curated counts, via the action and the Restock button", async () => {
      await setPool(KVH, 3);
      const n = await total();
      await run(WINDOWS.pool, "stockFromCatalogue");
      await eventually(async () => { assert.equal(await total(), catalogueSize, "Stock From Catalogue did not add the whole catalogue"); assert.equal(await poolCount(KVH), "3"); }, 150_000);
      await form(WINDOWS.pool, "setActiveExample", { exampleId: 0 });
      await eventually(async () => assert.equal(await total(), 0, "No example left rows"), 150_000);
      await page.locator('[id$="/sourcing-pool-restock"]').click();
      await eventually(async () => assert.equal(await total(), catalogueSize, `restock added ${await total()} kinds`), 150_000);
      const restocked = await names(pool());
      for (const kind of MODULE_KINDS) {
        await search(kind);
        await eventually(async () => assert.equal(await rowIn(pool(), kind).count(), 1, `restock missed ${kind}`));
      }
      await search("");
      await eventually(async () => assert.equal(await total(), catalogueSize));
      await form(WINDOWS.pool, "setActiveExample", { exampleId: 0 });
      await eventually(async () => assert.equal(await total(), 0));
      await run(WINDOWS.pool, "stockFromCatalogue");
      await eventually(async () => assert.equal(await total(), catalogueSize, "Stock From Catalogue action restocks"), 150_000);
      await form(WINDOWS.pool, "setActiveExample", { exampleId: 1 });
      await eventually(async () => assert.equal(await total(), n), 150_000);
      return { rows: n, restocked: restocked.length };
    });

    await step("Curation Set Count…: value, delta, negative value and unknown object", async () => {
      await fresh();
      const set = (args: Record<string, string | number>) => form(WINDOWS.curated, "curationSetCount", args);
      await set({ objectId: KVH_ID, value: 7 });
      await eventually(async () => assert.equal(await curatedCount(KVH), "7"));
      await set({ objectId: KVH_ID, delta: -2 });
      await eventually(async () => assert.equal(await curatedCount(KVH), "5"));
      await set({ objectId: KVH_ID, value: -1 });
      await settle(1200);
      assert.equal(await curatedCount(KVH), "5", "a negative value must be refused");
      await set({ objectId: "no-such-kind", value: 4 });
      await settle(1200);
      assert.equal((await curatedNames()).length, 1);
      await set({ objectId: KVH_ID, value: 0 });
      await eventually(async () => assert.ok(!(await curatedNames()).includes(KVH)));
      return {};
    });

    await step("Set Active Example…: Demo reloads the catalogue and empties the curation", async () => {
      await fresh();
      await setPool(KVH, 2);
      await form(WINDOWS.pool, "setActiveExample", { exampleId: 1 });
      await eventually(async () => { assert.equal(await curatedCount(KVH), "absent"); assert.ok((await names(pool())).includes(GLULAM)); }, 150_000);
      return {};
    });

    await step("Set Grid Copies Shown…: all three options redraw the Grid canvas", async () => {
      await fresh();
      await setPool(KVH, 3);
      await setPool(IPE, 2);
      await settle(2500);
      const hashes: Record<string, string> = {};
      for (const [index, key] of ["line", "representative", "count"].entries()) {
        await form(WINDOWS.grid, "setGridInstanceDisplay", { value: index });
        await settle(2500);
        hashes[key] = await canvasHash();
      }
      assert.equal(new Set(Object.values(hashes)).size, 3, `canvas hashes ${JSON.stringify(hashes)}`);
      return { hashes };
    });

    await step("Grid geometry: one beam, one slab and one window each draw a distinct canvas", async () => {
      await fresh();
      await form(WINDOWS.grid, "setGridInstanceDisplay", { value: 1 });
      const shot = async () => { await page.mouse.move(5, 5); await settle(2500); return canvasHash(); };
      const empty = await shot();
      assert.equal(await shot(), empty, "empty canvas unstable");
      await page.evaluate(() => 0);
      const hashes: Record<string, string> = { empty };
      for (const [kind, id] of [["beam", GLULAM], ["slab", KVH], ["window", CASEMENT]] as const) {
        await setPool(id, 1);
        hashes[kind] = await shot();
        await setPool(id, 0);
        await eventually(async () => assert.notEqual(await shot(), hashes[kind], `${kind} still drawn after removal`), 20_000);
      }
      assert.equal(new Set(Object.values(hashes)).size, 4, `canvas hashes ${JSON.stringify(hashes)}`);
      return { hashes };
    });

    await step("setContributions: the installed module packs show as module filter options", async () => {
      await showModules(page);
      const offered = (await pool().getByRole("button").allInnerTexts()).map(text => text.trim());
      for (const module of trees.keys()) assert.ok(offered.includes(moduleLabel(module, language)), `module ${module} missing from ${offered}`);
      return { offered };
    });

    await step("Note Shell Command and Record Tutorial are not user actions of the editor", async () => {
      await openActions(WINDOWS.pool);
      const ids = await page.evaluate(() => [...document.querySelectorAll('[id^="action."]')].map(item => item.id));
      await closeActions(WINDOWS.pool);
      assert.ok(!ids.includes("action.noteShellCommand") && !ids.includes("action.recordTutorial"), "palette exposes shell-only verbs");
      return { palette: ids.length };
    });
  } finally {
    await s.shot("final").catch(() => undefined);
    await writeFile(`${out}/editing-console-${language}.txt`, `${s.faults.join("\n")}\n`);
    await s.context.close();
  }
}

await runJourneys("marquee", journey);
