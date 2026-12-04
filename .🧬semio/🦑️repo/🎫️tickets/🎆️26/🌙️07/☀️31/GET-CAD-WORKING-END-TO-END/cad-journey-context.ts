import { assert, boot, cad, names, noticesSeen, observeArchiveLoads, panelNames, readArchiveLoads, runJourneys, session, type Browser } from "./journey-kit.ts";

/** 🖱️ Exercises the addressed Building pane context menu with real right-click and pointer selection in English and German.
 * Usage: `CAD_JOURNEY_CASES=cad-journey-context LANGS="en de" sh run-journeys.sh`.
 * @see ./journey-kit.ts */
export async function runCadContext(browser: Browser, language: "en" | "de", diagnostics = true) {
  const s = await session(browser, language);
  const { page, step, eventually, settle } = s;
  const n = names[language], c = cad(page);
  try {
    await observeArchiveLoads(page);
    if (diagnostics) {
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🧰️framework/🔨️modules/🧾️app-channel/🎚️interaction-commands/🟦️.ts"), async route => {
      const response = await route.fetch();
      const source = await response.text();
      if (!response.ok() || !source.includes("export class InteractionCommands")) throw new Error("context command instrumentation source missing");
      await route.fulfill({ response, body: source + `
const cadTraceContextMenu = InteractionCommands.prototype.contextMenu;
InteractionCommands.prototype.contextMenu = function(request) {
  const trace = globalThis.__cadContextDispatchTrace;
  if (trace) trace.push({ kind: "context-request", menu: request?.menu, surface: request?.surface, windowInstanceId: request?.windowInstanceId });
  return cadTraceContextMenu.call(this, request);
};
const cadTraceCommand = InteractionCommands.prototype.command;
InteractionCommands.prototype.command = function(bytes, viewState, dispatch) {
  const trace = globalThis.__cadContextDispatchTrace;
  const row = { kind: "command-input", length: bytes.length, bytes: Array.from(bytes.slice(0, 256)), dispatch, windowId: viewState?.windowId ?? viewState?.window_id ?? null };
  const armed = Boolean(trace && globalThis.__cadContextTraceCommands);
  if (armed) trace.push(row);
  return cadTraceCommand.call(this, bytes, viewState, dispatch).then(frames => {
    if (armed) trace.push({ kind: "command-reply", frames: frames.map(frame => Object.keys(frame)), faults: frames.filter(frame => "Fault" in frame).map(frame => frame.Fault) });
    return frames;
  }, error => { if (armed) trace.push({ kind: "command-error", error: String(error) }); throw error; });
};
` });
    });
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️surface-menu/🟦️.ts"), async route => {
      const response = await route.fetch();
      const source = await response.text();
      if (!response.ok() || !source.includes("function mapContextMenuSpecs")) throw new Error("context dispatch instrumentation source missing");
      await route.fulfill({ response, body: source + `
const cadTraceMapContextMenuSpecs = mapContextMenuSpecs;
mapContextMenuSpecs = function(specs, dispatch, keys) {
  return cadTraceMapContextMenuSpecs(specs, (action, args) => {
    if (globalThis.__cadContextDispatchTrace) globalThis.__cadContextDispatchTrace.push({ kind: "menu-action", action, args });
    return dispatch(action, args);
  }, keys);
};
` });
    });
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🏛️ShellHost/📨️window-invocation/🟦️.ts"), async route => {
      const response = await route.fetch();
      const source = await response.text();
      const marker = "const target = event.relatedTarget;";
      if (!source.includes(marker)) throw new Error("blur instrumentation source missing");
      const probe = `${marker} globalThis.__cadContextDispatchTrace?.push({ kind: "blur-boundary", target: target instanceof Element ? target.outerHTML.slice(0, 400) : String(target), current: event.currentTarget.outerHTML.slice(0, 400), owner: event.currentTarget.dataset.windowFocusOwner, targetOwner: target instanceof Element ? target.closest("[data-window-focus-owner]")?.getAttribute("data-window-focus-owner") : null });`;
      await route.fulfill({ response, body: source.replace(marker, probe) });
    });
    }
    await boot(s);
    await eventually(async () => {
      const startup = (await readArchiveLoads(page)).at(-1)?.terminal;
      assert.equal(startup?.state, "ready", "startup archive must be ready");
      assert.equal(startup?.completed, startup?.total);
    }, 120_000);
    await c.openPanel(panelNames[language].artifact);
    const row = c.buildingObject(n.buildingObjects[0]);
    const pane = c.window(n.windows[1]);
    const world = pane.locator("[data-instances-json]").first();
    const instanceIds = async () => {
      const rows = JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]") as { id: string }[];
      const ids = rows.map(item => item.id).sort();
      assert.equal(new Set(ids).size, ids.length, "Building instance ids must be unique");
      return ids;
    };
    const selectOriginal = async () => {
      await c.openPanel(panelNames[language].artifact);
      await row.click();
      const rowId = await row.getAttribute("id");
      assert.ok(rowId, "selected tree row has no id");
      let id = "";
      await eventually(async () => {
        assert.equal(await row.getAttribute("aria-selected"), "true");
        const selection = JSON.parse((await world.getAttribute("data-selection-json")) ?? "{}") as { selectedIds?: string[] };
        const guest = JSON.parse((await world.getAttribute("data-guest-selection-json")) ?? "{}") as { selectedIds?: string[] };
        assert.equal(selection.selectedIds?.length, 1);
        id = selection.selectedIds![0]!;
        assert.deepEqual(guest.selectedIds, [id], "the guest must acknowledge the painted tree selection");
        assert.ok(rowId.endsWith(`/${id}`) || rowId.endsWith(`␟${id}`), "selected world id must identify the clicked tree row");
        assert.ok((await instanceIds()).includes(id));
      });
      return id;
    };
    const invokeContextMenu = async (label: string, action: string, selectedId: string) => {
      const selected = async () => {
        const value = JSON.parse((await world.getAttribute("data-selection-json")) ?? "{}") as { selectedIds?: string[] };
        return value.selectedIds ?? [];
      };
      const guestSelected = async () => {
        const value = JSON.parse((await world.getAttribute("data-guest-selection-json")) ?? "{}") as { selectedIds?: string[] };
        return value.selectedIds ?? [];
      };
      assert.deepEqual(await selected(), [selectedId], "the painted object must survive until the context gesture");
      assert.deepEqual(await guestSelected(), [selectedId], "the guest must hold the same object before the context gesture");
      await page.evaluate(() => {
        (window as typeof window & { __cadContextDispatchTrace?: unknown[] }).__cadContextDispatchTrace = [];
        (window as typeof window & { __cadContextTraceCommands?: boolean }).__cadContextTraceCommands = true;
        const traceWindow = window as typeof window & { __cadSelectionObserver?: MutationObserver; __cadContextDispatchTrace?: unknown[] };
        traceWindow.__cadSelectionObserver?.disconnect();
        const host = document.querySelector<HTMLElement>("[data-surface-id='window:cad-play-building'][data-guest-selection-json]");
        if (host) {
          traceWindow.__cadSelectionObserver = new MutationObserver(() => traceWindow.__cadContextDispatchTrace?.push({ kind: "selection-change", guest: host.getAttribute("data-guest-selection-json"), painted: host.getAttribute("data-selection-json") }));
          traceWindow.__cadSelectionObserver.observe(host, { attributes: true, attributeFilter: ["data-guest-selection-json", "data-selection-json"] });
        }

        const target = window as typeof window & { __cadMenuClicks?: { id: string; action: string | null; trusted: boolean }[]; __cadMenuListener?: (event: MouseEvent) => void };
        if (target.__cadMenuListener) window.removeEventListener("click", target.__cadMenuListener, true);
        target.__cadMenuClicks = [];
        target.__cadMenuListener = event => {
          const item = event.target instanceof Element ? event.target.closest<HTMLElement>("[role=menuitem]") : null;
          if (item) target.__cadMenuClicks!.push({ id: item.id, action: item.getAttribute("data-menu-action"), trusted: event.isTrusted });
        };
        window.addEventListener("click", target.__cadMenuListener, true);
      });
      const beforeNotices = await noticesSeen(page);
      const beforeFaults = s.faults.length;
      const points = await world.evaluate(owner => {
        const box = owner.getBoundingClientRect();
        const points: { x: number; y: number }[] = [];
        for (let y = 0.18; y <= 0.88; y += 0.05) for (let x = 0.12; x <= 0.9; x += 0.04) {
          const point = { x: box.x + box.width * x, y: box.y + box.height * y };
          const hit = document.elementFromPoint(point.x, point.y);
          if (hit?.closest("[data-instances-json]") === owner && !hit.closest("button,input,textarea,select,[role=button],[role=menuitem]")) points.push(point);
        }
        return points;
      });
      let point: { x: number; y: number } | undefined;
      let hover: unknown;
      for (const candidate of points) {
        await page.mouse.move(candidate.x, candidate.y);
        await page.waitForTimeout(70);
        const sample = JSON.parse((await world.getAttribute("data-selection-json")) ?? "{}") as { hoverTarget?: { domain?: string; id?: string }; hoveredComponent?: { objectId?: string }; hoveredVortexFullId?: string | null };
        const target = sample.hoveredComponent?.objectId ?? (sample.hoverTarget?.domain === "object" ? sample.hoverTarget.id : undefined);
        if (!sample.hoveredVortexFullId && (target === selectedId || (!target && !sample.hoverTarget))) {
          await page.waitForTimeout(200);
          const stable = JSON.parse((await world.getAttribute("data-selection-json")) ?? "{}") as typeof sample;
          const stableTarget = stable.hoveredComponent?.objectId ?? (stable.hoverTarget?.domain === "object" ? stable.hoverTarget.id : undefined);
          if (!stable.hoveredVortexFullId && stableTarget === target && (stableTarget === selectedId || (!stableTarget && !stable.hoverTarget))) { point = candidate; hover = stable; break; }
        }
      }
      assert.ok(point, `no stable selected-object or empty-space context point among ${points.length} Building points`);
      assert.deepEqual(await selected(), [selectedId], "painted selection changed while locating the hovered object");
      assert.deepEqual(await guestSelected(), [selectedId], "guest selection changed while locating the hovered object");
      await page.mouse.click(point.x, point.y, { button: "right" });
      const menu = page.getByRole("menu").filter({ has: page.getByRole("menuitem").filter({ hasText: label }) }).last();
      await menu.waitFor({ state: "visible", timeout: 15_000 });
      const command = menu.getByRole("menuitem").filter({ hasText: label });
      assert.equal(await command.count(), 1, `context command must be unique: ${label}`);
      assert.notEqual(await command.getAttribute("aria-disabled"), "true", `context command must be enabled: ${label}`);
      assert.equal(await command.getAttribute("id"), action, "the displayed menu row must name the intended command");
      assert.equal(await command.getAttribute("data-menu-action"), action, "the menu row must have a dispatch action");
      assert.deepEqual(await selected(), [selectedId], "right-click must retain the painted object");
      assert.deepEqual(await guestSelected(), [selectedId], "right-click must retain the guest object");
      if (diagnostics) {
      const requests = await page.evaluate(() => (window as typeof window & { __cadContextDispatchTrace?: { kind?: string; surface?: { hits?: { domain: string; id: string }[]; selection?: { domain: string; ids: string[] }[] } }[] }).__cadContextDispatchTrace ?? []);
      const request = requests.find(event => event.kind === "context-request");
      const commandRows = requests as typeof requests & { bytes?: number[] }[];
      assert.ok(!commandRows.some(event => event.kind === "command-input" && new TextDecoder().decode(new Uint8Array(event.bytes)).includes("interactionSelect")), "right-click must not dispatch a selection command");
      const witnessedHover = hover as { hoverTarget?: { domain?: string; id?: string }; hoveredComponent?: { objectId?: string } };
      const hitId = witnessedHover.hoveredComponent?.objectId ?? (witnessedHover.hoverTarget?.domain === "object" ? witnessedHover.hoverTarget.id : undefined);
      assert.deepEqual(request?.surface?.hits, hitId ? [{ domain: "object", id: selectedId }] : [], `the context request must match the stable selected-object or empty-space hit: ${JSON.stringify(request)}`);
      assert.ok(request?.surface?.selection?.some(group => group.domain === "object" && group.ids.length === 1 && group.ids[0] === selectedId), "the context request must carry the same selected object");
      }
      await page.evaluate(() => { (window as typeof window & { __cadContextTraceCommands?: boolean }).__cadContextTraceCommands = true; });
      await command.click();
      const clicks = await page.evaluate(() => (window as typeof window & { __cadMenuClicks?: { id: string; action: string | null; trusted: boolean }[] }).__cadMenuClicks ?? []);
      assert.ok(clicks.some(click => click.id === action && click.action === action && click.trusted), `the menu command must receive a real pointer click: ${JSON.stringify(clicks)}`);
      return { point, hover, beforeNotices, beforeFaults, clicks };
    };
    const assertNoUnknownCommand = async (beforeNotices: Record<string, string>, beforeFaults: number) => {
      await settle(400);
      const notices = await noticesSeen(page);
      const fresh = Object.entries(notices).filter(([code, value]) => beforeNotices[code] !== value);
      const unknown = /(?:unknown|unbekannt).{0,80}(?:command|action|befehl|aktion)|(?:command|action|befehl|aktion).{0,80}(?:unknown|unbekannt)/iu;
      assert.deepEqual(fresh.filter(([code, value]) => unknown.test(`${code} ${value}`)), [], "context command produced an unknown-command notice");
      assert.deepEqual(s.faults.slice(beforeFaults).filter(value => unknown.test(value)), [], "context command produced an unknown-command fault");
      return fresh;
    };
    const trace = () => page.evaluate(() => (window as typeof window & { __cadContextDispatchTrace?: unknown[] }).__cadContextDispatchTrace ?? []);
    const runAction = async (label: string, action: string, kind: "duplicate" | "delete") => {
      let target = "", before: string[] = [];
      try {
        target = await selectOriginal();
        before = await instanceIds();
        assert.ok(before.includes(target));
        const menu = await invokeContextMenu(label, action, target);
        let after: string[] = [];
        await eventually(async () => {
          after = await instanceIds();
          if (kind === "duplicate") {
            assert.equal(after.length, before.length + 1, "duplicate must add exactly one Building instance");
            assert.ok(before.every(id => after.includes(id)), "duplicate must preserve each existing instance");
            assert.equal(after.filter(id => !before.includes(id)).length, 1);
          } else {
            assert.deepEqual(after, before.filter(id => id !== target), "delete must remove exactly the guest-selected and hovered object");
          }
        }, 20_000);
        const events = await trace() as { kind?: string; action?: string }[];
        if (diagnostics) {
        const actionIndex = events.findIndex(event => event.kind === "menu-action" && event.action === action);
        assert.ok(actionIndex >= 0, `missing actual menu action: ${JSON.stringify(events)}`);
        assert.ok(events.slice(actionIndex + 1).some(event => event.kind === "command-input"), `missing guest command input after menu action: ${JSON.stringify(events)}`);
        }
        return { target, before, after, point: menu.point, hover: menu.hover, clicks: menu.clicks, events, notices: await assertNoUnknownCommand(menu.beforeNotices, menu.beforeFaults) };
      } catch (error) {
        const painted = await world.getAttribute("data-selection-json").catch(() => null);
        const guest = await world.getAttribute("data-guest-selection-json").catch(() => null);
        const witness = { target, painted, guest, events: await trace(), before, after: await instanceIds().catch(() => []) };
        console.log("[context-witness]", JSON.stringify(witness));
        throw new Error(`${String(error)}; witness=${JSON.stringify(witness)}`);
      } finally {
        await page.evaluate(() => { const target = window as typeof window & { __cadContextDispatchTrace?: unknown[]; __cadContextTraceCommands?: boolean }; delete target.__cadContextDispatchTrace; delete target.__cadContextTraceCommands; });
      }
    };
    await step("right-click Building pane and duplicate", () => runAction(n.duplicate, "duplicateObject", "duplicate"));
    await step("right-click Building pane and delete", () => runAction(n.delete, "deleteObject", "delete"));
  } finally { await s.context.close(); }
}
if (import.meta.main) await runJourneys("cad-journey-context", runCadContext);
