import { assertMoveHistory, runAddHistory } from "./cad-journey-history.ts";
import { assert, boot, cad, names, panelNames, observeArchiveLoads, readArchiveLoads, runJourneys, session, type Browser } from "./journey-kit.ts";

/** ✏️ Cad editing journey (6020): add object, gumball drag moves and persists, duplicate, delete, one construct interaction to commit; English and German.
 * Usage: `bun cad-journey-editing.ts [en|de ...]`. Writes `cad-journey-editing.json` under `🗑️generated/journey`.
 * @see ./journey-kit.ts */

export async function runCadEditing(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, step, eventually, settle } = s;
  const n = names[language], c = cad(page);
  try {
    await observeArchiveLoads(page);
    await boot(s);
    await eventually(async () => {
      const loads = await readArchiveLoads(page);
      const startup = loads.at(-1)?.terminal;
      assert.equal(startup?.state, "ready", `startup archive has not settled: ${JSON.stringify(loads)}`);
      assert.equal(startup?.completed, startup?.total, "startup archive has uncompleted work");
    }, 120_000);
    await c.openPanel(panelNames[language].artifact);
    await eventually(async () => assert.ok(await c.treeCount() > 0, "tree empty"), 30_000);
    const base = await c.stableCount();
    await step("addObject adds a tree item", async () => {
      await c.palette(n.addObject);
      await eventually(async () => assert.equal(await c.treeCount(), base + 1), 15_000);
      return { before: base, after: await c.treeCount() };
    });
    await runAddHistory(s, c, base, language);
    const buildingInstances = async (): Promise<{ id: string; label: string }[]> => {
      const world = c.window(n.windows[1]).locator("[data-instances-json]").first();
      const instances = JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]") as { id: string; label: string }[];
      assert.equal(new Set(instances.map(instance => instance.id)).size, instances.length, "Building instance ids must be unique");
      return instances;
    };
    let originalSlab: { rowId: string; objectId: string } | undefined;
    let movement: { before: string; after: string; slab: { rowId: string; objectId: string } } | undefined;
    const selectSlab = async (original?: { rowId: string; objectId: string }) => {
      const other = c.buildingObject(n.buildingObjects[1]);
      const candidates = page.getByRole("treeitem").and(page.locator('[aria-level="1"]')).filter({ has: page.getByText(n.buildingObjects[0], { exact: true }) });
      const target = original ? candidates.and(page.locator(`[id=${JSON.stringify(original.rowId)}]`)) : candidates;
      assert.equal(await target.count(), 1, "the intended Slab row must be unique");
      const columnRowId = await other.getAttribute("id");
      assert.ok(columnRowId, "Column has no accessible row id");
      const rowNamesInstance = (rowId: string, instanceId: string) => rowId.endsWith(`/${instanceId}`) || rowId.endsWith(`␟${instanceId}`);
      await other.click();
      let columnId = "";
      await eventually(async () => {
        assert.equal(await other.getAttribute("aria-selected"), "true");
        const world = c.window(n.windows[1]).locator("[data-selection-json]").first();
        const selection = JSON.parse((await world.getAttribute("data-selection-json")) ?? "{}") as { selectedIds?: string[] };
        assert.equal(selection.selectedIds?.length, 1, "exactly one Building instance must be selected");
        columnId = selection.selectedIds![0]!;
        assert.ok((await buildingInstances()).some(instance => instance.id === columnId), "the Column selection identifies a Building instance");
        assert.ok(rowNamesInstance(columnRowId, columnId), "the selected world id names the clicked Column row");
      });
      await target.click();
      const id = await target.getAttribute("id");
      assert.ok(id, "selected object has no accessible row id");
      await eventually(async () => {
        assert.equal(await target.getAttribute("aria-selected"), "true");
        assert.equal(await other.getAttribute("aria-selected"), "false");
        assert.deepEqual(await page.getByRole("treeitem", { selected: true }).evaluateAll(rows => rows.map(row => row.id)), [id]);
      });
      let selectedId = "";
      await eventually(async () => {
        const world = c.window(n.windows[1]).locator("[data-selection-json]").first();
        const selection = JSON.parse((await world.getAttribute("data-selection-json")) ?? "{}") as { selectedIds?: string[] };
        assert.equal(selection.selectedIds?.length, 1, "exactly one Building instance must be selected");
        selectedId = selection.selectedIds![0]!;
        assert.ok(selectedId, "selected Building instance has no id");
        assert.notEqual(selectedId, columnId, "selection advances from the Column to the Slab");
        assert.ok(rowNamesInstance(id, selectedId), "the selected world id names the clicked Slab row");
        const selected = (await buildingInstances()).filter(instance => instance.id === selectedId);
        assert.equal(selected.length, 1, "the selected id identifies one Building instance");
        if (original) assert.equal(selectedId, original.objectId, "the original Slab remains the target");
      });
      return { rowId: id, objectId: selectedId };
    };
    await step("gumball: Dislocate utility shows a handle, an axis drag moves the selection and the position persists", async () => {
      const selected = c.buildingObject(n.buildingObjects[0]), other = c.buildingObject(n.buildingObjects[1]);
      try {
        const slab = await selectSlab();
        await c.openPanel(panelNames[language].inspection);
        const before = await c.selectedPosition(n.position);
        await c.activateDislocate(n.windows[1], n);
        const gumball = await c.dragGumball(n.windows[1]);
        await eventually(async () => {
          assert.notEqual(await c.selectedPosition(n.position), before, `position unchanged after dragging ${gumball.axis} for ${slab.objectId} from ${gumball.origin.join(", ")}`);
        }, 15_000);
        const after = await c.selectedPosition(n.position);
        await c.openPanel(panelNames[language].artifact);
        await other.click();
        await eventually(async () => assert.equal(await other.getAttribute("aria-selected"), "true"));
        await selected.click();
        await eventually(async () => assert.equal(await selected.getAttribute("aria-selected"), "true"));
        await c.openPanel(panelNames[language].inspection);
        await eventually(async () => assert.equal(await c.selectedPosition(n.position), after, "position snapped back after reselecting"));
        movement = { before, after, slab };
        return { before, after, gumball };
      } finally {
        await c.openPanel(panelNames[language].artifact);
      }
    });
    await step("undo and redo restore the positions of a gumball move", async () => {
      assert.ok(movement, "the original gumball move must finish first");
      const { before, after, slab } = movement;
      try {
        await assertMoveHistory(s, c, language, before, after, async () => {
          await c.openPanel(panelNames[language].artifact);
          await selectSlab(slab);
          await c.openPanel(panelNames[language].inspection);
        });
        return { before, moved: after, objectId: slab.objectId };
      } finally { await c.openPanel(panelNames[language].artifact); }
    });
    await step("duplicate adds a copy", async () => {
      originalSlab = await selectSlab();
      const selectedId = originalSlab.objectId;
      const before = (await buildingInstances()).map(instance => instance.id).sort();
      await c.palette(n.duplicate);
      let after: string[] = [];
      await eventually(async () => {
        after = (await buildingInstances()).map(instance => instance.id).sort();
        assert.equal(after.length, before.length + 1);
        assert.ok(before.every(id => after.includes(id)), "duplication preserves every existing instance");
      }, 15_000);
      return { before, after, selectedId };
    });
    await step("delete removes the selected object", async () => {
      assert.ok(originalSlab, "the original Slab was not identified before duplication");
      const selectedId = (await selectSlab(originalSlab)).objectId;
      const before = (await buildingInstances()).map(instance => instance.id).sort();
      assert.ok(before.includes(selectedId));
      await c.palette(n.delete);
      let after: string[] = [];
      await eventually(async () => {
        after = (await buildingInstances()).map(instance => instance.id).sort();
        assert.deepEqual(after, before.filter(id => id !== selectedId), "delete removes exactly the selected Building instance");
      }, 15_000);
      return { before, after, selectedId };
    });
    await step("Building Search starts and commits Place Wall", async () => {
      await page.keyboard.press("Escape");
      const before = (await buildingInstances()).map(instance => instance.id);
      const viewport = c.window(n.windows[1]);
      const frame = viewport.locator('[data-slot="window"]');
      const world = viewport.locator("[data-instances-json]").first();
      const search = frame.locator('[data-slot="search"][data-active="true"]');
      const searchLabel = language === "en" ? "Search" : "Suche";
      await frame.locator("button").filter({ hasText: new RegExp(`^\\s*${searchLabel}\\s*$`, "u") }).click();
      await search.locator('[data-slot="input"]').click({ timeout: 15_000 });
      await search.locator('[data-slot="search-possibles-toggle"]').click({ timeout: 15_000 });
      const wall = page.locator('[data-slot="search-autocomplete"] [role="option"][data-value="building.building.placeWall"]');
      await wall.waitFor({ state: "visible", timeout: 15_000 });
      const suggestion = await wall.locator(":scope > span").first().innerText();
      assert.equal(suggestion, language === "en" ? "PlaceWall" : "WandPlatzieren");
      await wall.click();
      await eventually(async () => assert.equal(await search.getAttribute("data-session-active", { timeout: 1_000 }), "true"), 15_000);
      const previewState = async (): Promise<{ id: string; position?: number[] }[]> => JSON.parse((await world.getAttribute("data-engagement-preview-json")) ?? "[]");
      const expectPreview = (id: string) => eventually(async () => {
        const preview = await previewState();
        assert.ok(preview.some(item => item.id === id), `expected ${id}, received ${preview.map(item => item.id).join(", ")}`);
      }, 15_000);
      const clickCanvas = async (columns: number[], previous?: { x: number; y: number }) => {
        const target = await world.evaluate((owner, { columns, previous }) => {
          const box = owner.getBoundingClientRect();
          const points = [0.64, 0.73, 0.55, 0.82, 0.46].flatMap(row => columns.map(column => ({ x: box.x + box.width * column, y: box.y + box.height * row })));
          const hits = points.map(point => {
            const node = document.elementFromPoint(point.x, point.y);
            return {
              point,
              owned: node?.closest("[data-instances-json]") === owner,
              control: Boolean(node?.closest("button,input,textarea,select,[role=button],[role=menuitem]")),
              tag: node?.tagName,
              slot: node?.getAttribute("data-slot"),
            };
          });
          const candidates = hits.filter(({ owned, control, point }) => owned && !control && (!previous || Math.hypot(point.x - previous.x, point.y - previous.y) > Math.min(box.width, box.height) * 0.2));
          return { candidates, bounds: box.toJSON(), sample: hits.slice(0, 5) };
        }, { columns, previous });
        assert.ok(target.candidates.length, `no exposed Building point ${JSON.stringify({ previous, ...target })}`);
        for (const { point, tag, slot } of target.candidates) {
          await page.mouse.move(point.x, point.y);
          let footprint: { anchor: number[]; cursor: number[] } | undefined;
          if (previous) {
            await eventually(async () => {
              const preview = await previewState();
              const anchor = preview.find(item => item.id === "anchor-a")?.position;
              const cursor = preview.find(item => item.id === "cursor")?.position;
              assert.ok(anchor && cursor && Math.abs(cursor[0]! - anchor[0]!) > 0.05 && Math.abs(cursor[1]! - anchor[1]!) > 0.05, "pointer has no non-degenerate ground preview");
              footprint = { anchor, cursor };
            }, 1_000).catch(() => undefined);
            if (!footprint) continue;
          }
          await page.mouse.click(point.x, point.y);
          return { point, footprint, tag, slot };
        }
        throw new Error(`no visible point produced a second Building footprint corner in ${JSON.stringify(target.bounds)}`);
      };
      await expectPreview("hint-first");
      const first = await clickCanvas([0.53, 0.42, 0.31, 0.6, 0.25]);
      await expectPreview("hint-second");
      const second = await clickCanvas([0.78, 0.86, 0.68, 0.93, 0.58], first.point);
      await eventually(async () => {
        const after = new Set((await buildingInstances()).map(instance => instance.id));
        assert.equal(after.size, before.length + 1, JSON.stringify({ first, second, before: before.length, after: after.size, preview: await previewState(), active: await search.getAttribute("data-session-active", { timeout: 1_000 }) }));
        assert.ok(before.every(id => after.has(id)), "Place Wall displaced an existing Building instance");
      }, 20_000);
      return { before: before.length, after: (await buildingInstances()).length, first, second };
    });
    await step("Catalogue Wall adds an object", async () => {
      await page.keyboard.press("Escape"); await c.openPanel(panelNames[language].artifact);
      const before = await c.stableCount();
      await c.openPanel(panelNames[language].catalogue);
      await page.getByRole("treeitem").filter({ hasText: /^\s*(Wall|Wand)\s*$/u }).first().click();
      await c.openPanel(panelNames[language].artifact);
      await eventually(async () => assert.equal(await c.treeCount(), before + 1), 20_000);
      return { before, after: await c.treeCount() };
    });
  } finally { await s.context.close(); }
}
if (import.meta.main) await runJourneys("cad-journey-editing", runCadEditing);
