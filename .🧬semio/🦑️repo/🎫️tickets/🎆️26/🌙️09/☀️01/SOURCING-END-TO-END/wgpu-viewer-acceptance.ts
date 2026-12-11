import { strict as assert } from "node:assert";
import type { Page } from "playwright";
import { curatedStepper, type CuratedProjectionWindow } from "./wgpu-curated-address.ts";

type Rect = [number, number, number, number];
type Node = { key: string; role: string; depth: number; label?: string; selected?: boolean; actionable?: boolean; editable?: boolean; pressed?: boolean; rect?: Rect };
type Window = { windowId: string; nodes: Node[] };
type Hit = { controlId: string; rect: Rect };
type Action = { seq: number; action: string; args?: string };
type Chrome = { hits: Hit[]; actions: Action[] };
const id = "beam-glulam-gl24h";
const words = { en: { name: "Glulam GL24h 200×400", headers: ["Name", "Module", "Typology", "Availability", "Curated"] }, de: { name: "Brettschichtholz GL24h 200×400", headers: ["Name", "Modul", "Typologie", "Verfügbarkeit", "Kuratiert"] } } as const;

/** 🪪️ Resolves the selected stock row from one accepted, ordered Viewer table frame. */
export function viewerRow(windows: Window[], objectId: string) {
  const candidates = windows.flatMap(window => window.nodes.flatMap((node, start) => {
    if (node.role !== "table" || !node.key.endsWith("::readonly-table") || node.depth !== 0) return [];
    const end = window.nodes.findIndex((next, index) => index > start && next.depth === 0);
    const nodes = window.nodes.slice(start, end < 0 ? undefined : end);
    const rows = nodes.filter(row => row.role === "row" && row.key.endsWith(".row." + objectId));
    return rows.map(row => ({ window: window.windowId, table: node, row, nodes }));
  }));
  assert.equal(candidates.length, 1, "Expected one accepted Viewer row " + objectId);
  const found = candidates[0]!;
  const cell = (column: number) => {
    const matches = found.nodes.filter(node => node.role === "cell" && node.key === found.row.key + ".cell." + column);
    assert.equal(matches.length, 1, "Expected one Viewer cell " + column);
    assert.equal(matches[0]!.depth, 2);
    return matches[0]!;
  };
  assert.equal(found.row.depth, 1);
  return { ...found, name: cell(0), count: cell(4) };
}

/** 👁️ Tests the real Editor → Viewer → Editor path on an already-ready Sourcing page. */
export async function viewerAcceptance(page: Page, language: "en" | "de") {
  const tree = async (): Promise<Window[]> => (await page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility()))).windows;
  const chrome = async (): Promise<Chrome> => page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()));
  const hit = async (controlId: string) => {
    await page.waitForFunction(async controlId => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).hits.some((hit: Hit) => hit.controlId === controlId), controlId, { timeout: 30000 });
    const hits = (await chrome()).hits.filter(hit => hit.controlId === controlId);
    assert.equal(hits.length, 1, "Expected one visible " + controlId);
    const [x, y, width, height] = hits[0]!.rect;
    assert.ok(width > 0 && height > 0);
    await page.mouse.click(x + width / 2, y + height / 2);
  };
  const role = async (name: "viewer" | "editor") => {
    await hit("playground.navbar.roles." + name);
    await page.waitForFunction(name => {
      const nodes = [...document.querySelectorAll<HTMLElement>('[data-semio-wgpu-accessibility] [data-node-key]')];
      const selected = nodes.filter(node => node.dataset.nodeKey === "playground.navbar.roles." + name);
      const other = nodes.filter(node => node.dataset.nodeKey === "playground.navbar.roles." + (name === "viewer" ? "editor" : "viewer"));
      return selected.length === 1 && other.length === 1 && selected[0]!.getAttribute("aria-pressed") === "true" && other[0]!.getAttribute("aria-pressed") === "false";
    }, name, { timeout: 120000 });
  };
  await page.waitForFunction(objectId => [...document.querySelectorAll<HTMLElement>('[data-semio-wgpu-accessibility] [data-node-key]')].some(node => /sourcing.?pool/iu.test(node.dataset.window ?? "") && node.dataset.nodeKey?.endsWith(".row." + objectId + ".curated.stepper")), id, { timeout: 30000 });
  const stepper = curatedStepper(await tree() as CuratedProjectionWindow[], /sourcing.?pool/iu, id, "curated");
  if (stepper.node.valueNow !== 2) {
    const cursor = (await chrome()).actions.at(-1)?.seq ?? 0;
    const input = page.locator('[data-semio-wgpu-accessibility] [data-node-key=' + JSON.stringify(stepper.node.key) + ']').and(page.locator('[data-window=' + JSON.stringify(stepper.window) + ']'));
    assert.equal(await input.count(), 1);
    await input.fill("2");
    await input.press("Enter");
    await page.waitForFunction(async ({ cursor, id }) => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).actions.some((action: Action) => action.seq > cursor && action.action === "curationSetCount" && action.args && (() => { const args = JSON.parse(action.args!); return args.objectId === id && Number(args.value) === 2; })()), { cursor, id }, { timeout: 30000 });
  }
  await page.waitForFunction(objectId => [...document.querySelectorAll<HTMLElement>('[data-semio-wgpu-accessibility] [data-node-key]')].some(node => /sourcing.?pool/iu.test(node.dataset.window ?? "") && node.dataset.nodeKey?.endsWith(".row." + objectId + ".curated.stepper") && node.getAttribute("aria-valuenow") === "2"), id, { timeout: 30000 });
  await role("viewer");
  await page.waitForFunction(async objectId => { const dump = JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility()); return dump.windows.some((window: Window) => window.nodes.some((node: Node) => node.role === "cell" && node.key.endsWith(".row." + objectId + ".cell.4") && node.label === "2")); }, id, { timeout: 120000 });
  const before = viewerRow(await tree(), id);
  assert.equal(before.name.label, words[language].name);
  assert.equal(before.count.label, "2");
  assert.deepEqual(before.nodes.filter(node => node.role === "columnheader").map(node => node.label), [...words[language].headers]);
  assert.ok(before.nodes.every(node => !node.editable), "Viewer table exposes an editable control");
  assert.equal(before.row.actionable, true, "Viewer row is not keyboard selectable");
  assert.ok(before.row.rect && before.row.rect[2] > 4 && before.row.rect[3] > 4, "Viewer row is not visibly painted");
  const semantic = page.locator('[data-semio-wgpu-accessibility] [data-window=' + JSON.stringify(before.window) + '] [data-node-key=' + JSON.stringify(before.row.key) + ']');
  assert.equal(await semantic.count(), 1);
  assert.equal(await semantic.evaluate(node => node.getAttribute("role") === "row" && node.parentElement?.getAttribute("role") === "table" && node.querySelectorAll('[role="cell"]').length === 5), true, "Viewer row is not in the mounted semantic table");
  const origin = new URL(page.url()).origin;
  await page.context().grantPermissions(["clipboard-read", "clipboard-write"], { origin });
  try {
    await page.evaluate(() => navigator.clipboard.writeText("semio-viewer-sentinel"));
    const waitPick = async (cursor: number) => {
      await page.waitForFunction(async ({ cursor, id }) => { const d = JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()); return d.actions.some((action: Action) => { if (action.seq <= cursor || action.action !== "interactionSelect" || !action.args) return false; const args = JSON.parse(action.args); return args.method === "pick" && JSON.parse(args.targets).some((target: any) => target.id === id); }); }, { cursor, id }, { timeout: 30000 });
      await page.waitForFunction(async objectId => { const dump = JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility()); return dump.windows.some((window: Window) => window.nodes.some((node: Node) => node.role === "row" && node.key.endsWith(".row." + objectId) && node.selected === true)); }, id, { timeout: 30000 });
    };
    const keyboardCursor = (await chrome()).actions.at(-1)?.seq ?? 0;
    await semantic.focus();
    await semantic.press("Enter");
    await waitPick(keyboardCursor);
    const pointerCursor = (await chrome()).actions.at(-1)?.seq ?? 0;
    const [x, y, width, height] = before.row.rect;
    await page.mouse.click(x + Math.min(width / 4, 80), y + height / 2);
    await waitPick(pointerCursor);
    await page.locator("#semio-wgpu-canvas").focus();
    await page.keyboard.press("ControlOrMeta+c");
    await page.waitForFunction(async objectId => { try { const text = await navigator.clipboard.readText(); const packet = JSON.parse(text); return packet.schema === "sourcing.clipboard.v1" && Array.isArray(packet.items) && packet.items.length === 1 && packet.items[0].objectId === objectId && packet.items[0].count === 2; } catch { return false; } }, id, { timeout: 30000 });
    const copied = JSON.parse(await page.evaluate(() => navigator.clipboard.readText()));
    assert.deepEqual(copied, { schema: "sourcing.clipboard.v1", items: [{ objectId: id, count: 2 }] });
    const after = viewerRow(await tree(), id);
    assert.equal(after.name.label, before.name.label);
    assert.equal(after.count.label, before.count.label);
    assert.equal(after.row.selected, true);
    await role("editor");
    await page.waitForFunction(objectId => [...document.querySelectorAll<HTMLElement>('[data-semio-wgpu-accessibility] [data-node-key]')].some(node => /sourcing.?pool/iu.test(node.dataset.window ?? "") && node.dataset.nodeKey?.endsWith(".row." + objectId + ".curated.stepper") && node.getAttribute("aria-valuenow") === "2"), id, { timeout: 120000 });
    return { language, objectId: id, count: 2, headers: words[language].headers, copied };
  } finally {
    await page.context().clearPermissions();
  }
}
