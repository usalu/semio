import { test } from "bun:test";
import { expect } from "@playwright/test";
import { chromium, webkit, type Locator, type Page } from "playwright";
import { durableBrowserDocumentRevision } from "./💾️checkpoint.ts";
import { focusBoardOutlineOption } from "./outline.ts";
import largeBoardFixture from "./large-board-graph.json";
import { largeBoardGraphMl } from "./large-board-graph.ts";
import bulkDeleteFixture from "./bulk-delete.json";
import { bulkDeleteEdgeIds, bulkDeleteGraphMl } from "./bulk-delete.ts";

const address = process.env.REWRITING_RELEASE_URL;
const smoke = address ? test : test.skip;
const useWebKit = process.env.PLAYWRIGHT_RELEASE_ENGINE === "webkit";

function launchBrowser() {
  const channel = process.env.PLAYWRIGHT_BROWSER_CHANNEL;
  return useWebKit ? webkit.launch() : chromium.launch(channel ? { channel } : {});
}

async function downloadWorkingGraph(page: Page) {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  await page.getByRole("menuitem", { name: "Export Graph……", exact: true }).click();
  await expect(page.getByRole("combobox", { name: "Format", exact: true })).toHaveText("JSON (complete)");
  const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "Execute", exact: true }).click()]);
  const chunks: Buffer[] = [];
  for await (const chunk of await download.createReadStream()) chunks.push(Buffer.from(chunk));
  return { bytes: Buffer.concat(chunks), filename: download.suggestedFilename() };
}

async function dragBoardLink(page: Page, board: Locator, source: string, target: string) {
  const handles = [source, target];
  await expect.poll(async () => {
    const raw = await board.getAttribute("data-board-handle-positions-json");
    const rows = raw ? JSON.parse(raw).rows as [string, number, number][] : [];
    return handles.every(id => rows.some(row => row[0] === id));
  }, { timeout: 120_000 }).toBe(true);
  const points = await board.evaluate((element, ids) => {
    const box = element.getBoundingClientRect();
    const camera = JSON.parse(element.getAttribute("data-board-camera-json")!);
    const rows = JSON.parse(element.getAttribute("data-board-handle-positions-json")!).rows as [string, number, number][];
    return ids.map(id => {
      const row = rows.find(entry => entry[0] === id);
      if (!row) throw new Error(`Handle ${id} is not visible`);
      return { x: box.left + (row[1] - camera.x) * camera.zoom + box.width / 2, y: box.top + (row[2] - camera.y) * camera.zoom + box.height / 2 };
    });
  }, handles);
  await page.mouse.move(points[0]!.x, points[0]!.y);
  await page.mouse.down();
  await page.mouse.move(points[1]!.x, points[1]!.y, { steps: 20 });
  await page.mouse.up();
}

smoke("an unknown Pages URL links back to a ready editor", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US" });
  try {
    const page = await context.newPage();
    const missing = new URL("/unrecognized-editor-address/", address);
    const response = await page.goto(missing.href, { waitUntil: "domcontentloaded" });
    expect(response?.status()).toBe(404);
    await expect(page.getByRole("alert").getByText("This page does not exist. Choose an editor.", { exact: true })).toBeVisible();
    const editor = page.getByRole("link", { name: /^Graph rewriting/u });
    await expect(editor).toHaveAttribute("href", "/?example=demo");
    await editor.click();
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
  } finally {
    await context.close();
    await browser.close();
  }
}, 180_000);

smoke("all four graph panes use the shared 2D board", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    for (const [tab, surface] of [["Rule: find", "lhs"], ["Rule: replace", "rhs"], ["Before", "before"], ["After", "after"]]) {
      const board = page.locator(`.semio-board-2d-host[data-surface-id="trinity.rewriting.${surface}"][data-board-nodes]`);
      if (!(await board.isVisible())) await page.getByRole("tab", { name: tab, exact: true }).click();
      await expect(board).toBeVisible({ timeout: 120_000 });
      await expect(board.locator("canvas[aria-label]")).toBeVisible();
      await expect(board).toHaveAttribute("data-board-snapshot-parsed", "true", { timeout: 120_000 });
      await expect(board).toHaveAttribute("data-board-nodes", /^[1-9]\d*$/u);
    }
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("same-kind rule windows keep independent board selections", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    const url = new URL(address!);
    url.searchParams.set("example", "demo");
    await page.goto(url.href, { waitUntil: "domcontentloaded" });
    const boards = page.locator('.semio-board-2d-host[data-surface-id="trinity.rewriting.lhs"]');
    if (!(await boards.isVisible())) await page.getByRole("tab", { name: "Rule: find", exact: true }).click();
    const opened = boards.first();
    await expect(opened).toHaveAttribute("data-board-snapshot-parsed", "true", { timeout: 120_000 });
    await expect(opened).toHaveAttribute("data-window-instance-id", /.+/u);
    const originalWindow = (await opened.getAttribute("data-window-instance-id"))!;
    const boardFor = (id: string) => boards.and(page.locator(`[data-window-instance-id=${JSON.stringify(id)}]`));
    const original = boardFor(originalWindow);
    const readIds = async (board: Locator) => Object.keys(JSON.parse(await board.getAttribute("data-board-positions-json") ?? "{}") as Record<string, unknown>).sort();
    const ids = () => readIds(original);
    while ((await ids()).length < 2) {
      const count = (await ids()).length;
      await page.getByRole("button", { name: "Add rule node", exact: true }).first().click();
      await expect.poll(async () => (await ids()).length, { timeout: 120_000 }).toBeGreaterThan(count);
    }
    const [firstId, secondId] = await ids();
    await original.locator("canvas[tabindex='0']").click();
    await page.keyboard.press("ControlOrMeta+Shift+N");
    await expect(boards).toHaveCount(2, { timeout: 120_000 });
    const windowIds = await boards.evaluateAll(elements => elements.map(element => element.getAttribute("data-window-instance-id")));
    expect(windowIds.every(Boolean)).toBe(true);
    expect(new Set(windowIds).size).toBe(2);
    expect(windowIds).toContain(originalWindow);
    const duplicate = boardFor(windowIds.find(id => id !== originalWindow)!);
    await expect(duplicate).toHaveAttribute("data-board-snapshot-parsed", "true", { timeout: 120_000 });
    await (await focusBoardOutlineOption(original, firstId!)).press("Enter");
    await expect(original).toHaveAttribute("data-board-selection-json", JSON.stringify([firstId]));
    await (await focusBoardOutlineOption(duplicate, secondId!)).press("Enter");
    await expect(duplicate).toHaveAttribute("data-board-selection-json", JSON.stringify([secondId]));
    await expect(original).toHaveAttribute("data-board-selection-json", JSON.stringify([firstId]));
    await original.locator("canvas[tabindex='0']").focus();
    await expect(original).toHaveAttribute("data-board-selection-json", JSON.stringify([firstId]));
    await expect(duplicate).toHaveAttribute("data-board-selection-json", JSON.stringify([secondId]));
    const beforeDelete = await ids();
    const afterDelete = beforeDelete.filter(id => id !== secondId);
    await duplicate.locator("canvas[tabindex='0']").press("Delete");
    await expect.poll(ids, { timeout: 120_000 }).toEqual(afterDelete);
    await expect.poll(() => readIds(duplicate), { timeout: 120_000 }).toEqual(afterDelete);
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Undo", exact: true }).click();
    await expect.poll(ids, { timeout: 120_000 }).toEqual(beforeDelete);
    await expect.poll(() => readIds(duplicate), { timeout: 120_000 }).toEqual(beforeDelete);
    await (await focusBoardOutlineOption(original, firstId!)).press("Enter");
    await (await focusBoardOutlineOption(duplicate, secondId!)).press("Enter");
    await expect(original).toHaveAttribute("data-board-selection-json", JSON.stringify([firstId]));
    await expect(duplicate).toHaveAttribute("data-board-selection-json", JSON.stringify([secondId]));
    const toolbarDelete = original.locator("xpath=ancestor::*[@data-ui-node-key='trinity-rewriting.lhs.body'][1]").locator('[data-ui-node-key="trinity-rewriting.lhs.delete"]');
    await toolbarDelete.click();
    const afterToolbarDelete = beforeDelete.filter(id => id !== firstId);
    await expect.poll(ids, { timeout: 120_000 }).toEqual(afterToolbarDelete);
    await expect.poll(() => readIds(duplicate), { timeout: 120_000 }).toEqual(afterToolbarDelete);
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Undo", exact: true }).click();
    await expect.poll(ids, { timeout: 120_000 }).toEqual(beforeDelete);
    await expect.poll(() => readIds(duplicate), { timeout: 120_000 }).toEqual(beforeDelete);
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("the rule viewer browses both sides on the shared 2D board", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    const url = new URL(address!);
    url.searchParams.set("role", "viewer");
    url.searchParams.set("example", "demo");
    await page.goto(url.href, { waitUntil: "domcontentloaded" });
    for (const [tab, side] of [["Rule left side", "left"], ["Rule right side", "right"]]) {
      const board = page.locator('.semio-board-2d-host[data-surface-id="trinity.rewriting.view.' + side + '"]');
      const tabButton = page.getByRole("tab", { name: tab, exact: true });
      await expect(tabButton.or(board).filter({ visible: true }).first()).toBeVisible({ timeout: 120_000 });
      if (!(await board.isVisible())) await tabButton.click();
      await expect(board).toHaveAttribute("data-board-snapshot-parsed", "true", { timeout: 120_000 });
      await expect(board).toHaveAttribute("data-board-nodes", /^[1-9]\d*$/u);
      const canvas = board.locator("canvas[aria-label]");
      await expect(canvas).toHaveAttribute("tabindex", "0");
      await board.getByRole("button", { name: "Board elements", exact: true }).click();
      const outline = board.getByRole("listbox", { name: "Board elements" });
      await expect(outline).toHaveAttribute("aria-readonly", "true");
      await expect(outline.getByRole("option").first()).toBeVisible();
      const selection = await board.getAttribute("data-board-selection-json");
      await outline.press("Enter");
      expect(await board.getAttribute("data-board-selection-json")).toBe(selection);
      await outline.press("Escape");
      await expect(canvas).toBeFocused();
      const cameraKeyHandled = await canvas.evaluate(element => {
        const event = new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true, cancelable: true });
        return !element.dispatchEvent(event);
      });
      expect(cameraKeyHandled).toBe(true);
      await canvas.press("Shift+F10");
      await expect(canvas).toBeFocused();
      await expect(page.getByRole("menu")).toHaveCount(0);
    }
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("cyclic, parallel and self-loop connections can be drawn and restored", async () => {
  const authoredPositions = { a: [-100, 0], b: [0, 80], c: [100, 0] };
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Graph…", exact: true }).click()]);
    await chooser.setFiles({ name: "cycle.graphml", mimeType: "application/graphml+xml", buffer: Buffer.from(await Bun.file(new URL("./cycle.graphml", import.meta.url)).arrayBuffer()) });
    const beforeBoards = page.locator('[data-surface-id="trinity.rewriting.before"][data-board-nodes]');
    if (!(await beforeBoards.isVisible())) await page.getByRole("tab", { name: "Before", exact: true }).click();
    await expect(beforeBoards).toHaveAttribute("data-window-instance-id", /.+/u, { timeout: 120_000 });
    const originalWindow = (await beforeBoards.getAttribute("data-window-instance-id"))!;
    const board = beforeBoards.and(page.locator(`[data-window-instance-id=${JSON.stringify(originalWindow)}]`));
    await expect(board).toHaveAttribute("data-board-nodes", "3", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", "2", { timeout: 120_000 });
    await expect.poll(async () => JSON.parse(await board.getAttribute("data-board-positions-json") ?? "{}"), { timeout: 120_000 }).toMatchObject(authoredPositions);
    await expect.poll(async () => {
      const raw = await board.getAttribute("data-board-handle-positions-json");
      const rows = raw ? JSON.parse(raw).rows : undefined;
      return rows?.filter((row: unknown[]) => row[0] === "r1:cout" || row[0] === "r1:ain") ?? [];
    }, { timeout: 120_000 }).toHaveLength(2);
    const annotations = board.locator(".semio-board-2d-annotations");
    await expect(annotations.getByText(/^Feed line(?: · .+)?$/u)).toBeVisible({ timeout: 120_000 });
    await expect(annotations.getByText("bc", { exact: true })).toHaveCount(0);
    const outline = await focusBoardOutlineOption(board, "b");
    await outline.press("Enter");
    await expect(board).toHaveAttribute("data-board-selection-json", JSON.stringify(["b"]));
    await expect(board.locator("canvas[tabindex='0']")).toBeFocused();
    await dragBoardLink(page, board, "r1:cout", "r1:ain");
    await expect(board).toHaveAttribute("data-board-edges", "3", { timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Undo", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-edges", "2", { timeout: 120_000 });
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Redo", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-edges", "3", { timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    await dragBoardLink(page, board, "r1:cout", "r1:ain");
    await expect(board).toHaveAttribute("data-board-edges", "4", { timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    await dragBoardLink(page, board, "r1:aout", "r1:ain");
    await expect(board).toHaveAttribute("data-board-edges", "5", { timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(board).toHaveAttribute("data-board-edges", "5", { timeout: 120_000 });
    await expect.poll(async () => JSON.parse(await board.getAttribute("data-board-positions-json") ?? "{}"), { timeout: 120_000 }).toMatchObject(authoredPositions);
    await expect(annotations.getByText(/^Feed line(?: · .+)?$/u)).toBeVisible({ timeout: 120_000 });
    const box = await board.boundingBox();
    if (!box) throw new Error("The reloaded board has no visible bounds");
    const center = await board.evaluate(element => {
      const bounds = element.getBoundingClientRect();
      const camera = JSON.parse(element.getAttribute("data-board-camera-json")!);
      const positions = JSON.parse(element.getAttribute("data-board-positions-json")!) as Record<string, [number, number]>;
      return { x: bounds.left + (positions.b![0] - camera.x) * camera.zoom + bounds.width / 2, y: bounds.top + (positions.b![1] - camera.y) * camera.zoom + bounds.height / 2 };
    });
    await page.mouse.move(center.x, center.y);
    for (let attempt = 0; attempt < 8 && !(await annotations.getByText("out", { exact: true }).first().isVisible()); attempt += 1) {
      await page.mouse.wheel(0, -120);
      await page.waitForTimeout(300);
    }
    await expect(annotations.getByText("out", { exact: true }).first()).toBeVisible({ timeout: 120_000 });
    await expect(annotations.getByText("in", { exact: true }).first()).toBeVisible({ timeout: 120_000 });
    await expect(annotations).toHaveCSS("pointer-events", "none");
    const beforeLastLink = await page.evaluate(durableBrowserDocumentRevision);
    await dragBoardLink(page, board, "r1:bout", "r1:bin");
    await expect(board).toHaveAttribute("data-board-edges", "6", { timeout: 120_000 });
    await expect.poll(() => page.evaluate(durableBrowserDocumentRevision), { timeout: 120_000 }).toBeGreaterThan(beforeLastLink);
    const beforeUndo = await page.evaluate(durableBrowserDocumentRevision);
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Undo", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-edges", "5", { timeout: 120_000 });
    await expect.poll(() => page.evaluate(durableBrowserDocumentRevision), { timeout: 120_000 }).toBeGreaterThan(beforeUndo);
    const readPositions = async () => JSON.parse(await board.getAttribute("data-board-positions-json") ?? "{}") as Record<string, [number, number]>;
    const startPoint = await board.evaluate(element => {
      const box = element.getBoundingClientRect();
      const camera = JSON.parse(element.getAttribute("data-board-camera-json")!);
      const positions = JSON.parse(element.getAttribute("data-board-positions-json")!) as Record<string, [number, number]>;
      const [x, y] = positions.b!;
      const cx = box.left + box.width / 2 + (x - camera.x) * camera.zoom;
      const cy = box.top + box.height / 2 + (y - camera.y) * camera.zoom;
      return { x: cx, y: cy, dx: cx + 70 < box.right ? 65 : -65 };
    });
    const beforeMove = await page.evaluate(durableBrowserDocumentRevision);
    await page.mouse.click(startPoint.x, startPoint.y);
    await expect(board).toHaveAttribute("data-board-selection-json", JSON.stringify(["b"]));
    await page.mouse.move(startPoint.x, startPoint.y);
    await page.mouse.down();
    await page.mouse.move(startPoint.x + startPoint.dx, startPoint.y, { steps: 12 });
    await page.mouse.up();
    await expect.poll(async () => Math.abs((await readPositions()).b?.[0] ?? 0), { timeout: 120_000 }).toBeGreaterThan(10);
    await expect.poll(() => page.evaluate(durableBrowserDocumentRevision), { timeout: 120_000 }).toBeGreaterThan(beforeMove);
    const moved = await readPositions();
    expect(moved).toMatchObject({ a: authoredPositions.a, c: authoredPositions.c });
    await page.reload({ waitUntil: "domcontentloaded" });
    if (!(await board.isVisible())) await page.getByRole("tab", { name: "Before", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-edges", "5", { timeout: 120_000 });
    await expect.poll(readPositions, { timeout: 120_000 }).toEqual(moved);
    const { bytes } = await downloadWorkingGraph(page);
    const exchange = JSON.parse(bytes.toString("utf8")) as {
      graph: { edges: { source: { value: string }, target: { value: string }, sourcePort: string, targetPort: string, label: string }[] };
    };
    expect(exchange.graph.edges.find(edge => edge.source.value === "a" && edge.target.value === "b")?.label).toBe("Feed line");
    expect(exchange.graph.edges.map(edge => [edge.source.value, edge.sourcePort, edge.target.value, edge.targetPort].join("/")).sort()).toEqual([
      "a/out/a/in",
      "a/out/b/in",
      "b/out/c/in",
      "c/out/a/in",
      "c/out/a/in",
    ]);
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("the Puzzle board loads large parallel graphs across scene resource pages", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    const beforeImport = await page.evaluate(durableBrowserDocumentRevision);
    const cycle = await Bun.file(new URL("./cycle.graphml", import.meta.url)).text();
    const label = "Paged edge annotation ".repeat(22).trim();
    const lateLabel = "Far-end link " + label;
    const parallels = Array.from({ length: 449 }, (_, index) =>
      `<edge id="parallel-${index}" source="a" target="b" sourceport="out" targetport="in"><data key="edge-kind">Connection</data><data key="edge-label">${index === 448 ? lateLabel : label}</data></edge>`,
    ).join("\n");
    const graph = cycle.replace("</graph>", `${parallels}\n</graph>`);
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Graph…", exact: true }).click()]);
    await chooser.setFiles({ name: "parallel.graphml", mimeType: "application/graphml+xml", buffer: Buffer.from(graph) });
    const beforeBoards = page.locator('[data-surface-id="trinity.rewriting.before"][data-board-nodes]');
    if (!(await beforeBoards.isVisible())) await page.getByRole("tab", { name: "Before", exact: true }).click();
    await expect(beforeBoards).toHaveAttribute("data-window-instance-id", /.+/u, { timeout: 120_000 });
    const originalWindow = (await beforeBoards.getAttribute("data-window-instance-id"))!;
    const board = beforeBoards.and(page.locator(`[data-window-instance-id=${JSON.stringify(originalWindow)}]`));
    await expect(board).toHaveAttribute("data-board-nodes", "3", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", "451", { timeout: 120_000 });
    await expect.poll(() => page.evaluate(durableBrowserDocumentRevision), { timeout: 120_000 }).toBeGreaterThan(beforeImport);
    const beforeLink = await page.evaluate(durableBrowserDocumentRevision);
    await dragBoardLink(page, board, "r1:cout", "r1:ain");
    await expect(board).toHaveAttribute("data-board-edges", "452", { timeout: 120_000 });
    await expect.poll(() => page.evaluate(durableBrowserDocumentRevision), { timeout: 120_000 }).toBeGreaterThan(beforeLink);
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    if (!(await board.isVisible())) await page.getByRole("tab", { name: "Before", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-nodes", "3", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", "452", { timeout: 120_000 });
    await expect.poll(async () => JSON.parse(await board.getAttribute("data-board-positions-json") ?? "{}"), { timeout: 120_000 }).toMatchObject({ a: [-100, 0], b: [0, 80], c: [100, 0] });
    const outline = board.locator("[data-canvas-outline]").getByRole("listbox");
    await outline.focus({ timeout: 120_000 });
    await page.keyboard.type("far-end");
    await expect.poll(() => outline.evaluate(list => {
      const active = list.getAttribute("aria-activedescendant");
      return active ? list.ownerDocument.getElementById(active)?.getAttribute("data-outline-target") : null;
    }), { timeout: 15_000 }).toBe("parallel-448");
    const option = outline.locator('[data-outline-target="parallel-448"]');
    await expect(option).toHaveAttribute("aria-selected", "false");
    expect(Number(await option.getAttribute("aria-posinset"))).toBeGreaterThan(48);
    await outline.press("Enter");
    await expect(board).toHaveAttribute("data-board-selection-json", JSON.stringify(["parallel-448"]));
    await expect(board.locator("canvas[tabindex='0']")).toBeFocused();
    const { bytes } = await downloadWorkingGraph(page);
    const exchange = JSON.parse(bytes.toString("utf8")) as { graph: { edges: { id: { value: string }, source: { value: string }, target: { value: string }, sourcePort: string, targetPort: string, label: string }[] } };
    expect(new Set(exchange.graph.edges.map(edge => edge.id.value)).size).toBe(452);
    expect(exchange.graph.edges.filter(edge => edge.source.value === "a" && edge.target.value === "b")).toHaveLength(450);
    expect(exchange.graph.edges.filter(edge => edge.label === label)).toHaveLength(448);
    expect(exchange.graph.edges.filter(edge => edge.label === lateLabel).map(edge => edge.id.value)).toEqual(["parallel-448"]);
    expect(exchange.graph.edges.filter(edge => edge.source.value === "c" && edge.target.value === "a").map(edge => [edge.sourcePort, edge.targetPort])).toEqual([["out", "in"]]);
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("the editable Puzzle Board reaches later graph pages without changing the document", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    const revision = () => page.evaluate(durableBrowserDocumentRevision);
    const originalRevision = await revision();
    const importGraphMl = async (name: string, buffer: Buffer) => {
      await page.getByRole("menuitem", { name: "File", exact: true }).click();
      const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Graph…", exact: true }).click()]);
      await chooser.setFiles({ name, mimeType: "application/graphml+xml", buffer });
    };
    const largeGraph = Buffer.from(largeBoardGraphMl());
    await importGraphMl("large-board.graphml", largeGraph);
    const board = page.locator('.semio-board-2d-host[data-surface-id="trinity.rewriting.before"]');
    if (!(await board.isVisible())) await page.getByRole("tab", { name: "Before", exact: true }).click();
    const label = page.locator('[data-ui-node-key="trinity.rewriting.before.page"]');
    const next = page.locator('[data-ui-node-key="trinity.rewriting.before.next"]');
    const previous = page.locator('[data-ui-node-key="trinity.rewriting.before.previous"]');
    await expect(label).toHaveText("Page 1 of 2", { timeout: 120_000 });
    await expect(label).toHaveAttribute("aria-live", "polite");
    await expect(board).toHaveAttribute("data-board-nodes", String(largeBoardFixture.firstPage.nodes), { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", String(largeBoardFixture.firstPage.edges));
    await expect.poll(revision, { timeout: 120_000 }).toBeGreaterThan(originalRevision);
    const importedRevision = await revision();
    await next.click();
    await expect(label).toHaveText("Page 2 of 2", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-nodes", String(largeBoardFixture.secondPage.nodes), { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", String(largeBoardFixture.secondPage.edges));
    await expect(next).toBeDisabled();
    const last = largeBoardFixture.nodes - 1;
    const lastId = "n" + String(last).padStart(3, "0");
    const positions = JSON.parse((await board.getAttribute("data-board-positions-json"))!) as Record<string, [number, number]>;
    expect(positions[lastId]).toEqual([
      (last % largeBoardFixture.columns) * largeBoardFixture.xSpacing,
      Math.floor(last / largeBoardFixture.columns) * largeBoardFixture.ySpacing,
    ]);
    const outline = await focusBoardOutlineOption(board, largeBoardFixture.loopId);
    await outline.press("Enter");
    await expect(board).toHaveAttribute("data-board-selection-json", JSON.stringify([largeBoardFixture.loopId]));
    const source = await focusBoardOutlineOption(board, lastId);
    await source.press("Enter");
    await expect(board).toHaveAttribute("data-board-selection-json", JSON.stringify([lastId]));
    const createRule = page.getByRole("button", { name: "Create rule from selection", exact: true });
    await expect(createRule).toBeEnabled();
    await previous.click();
    await expect(label).toHaveText("Page 1 of 2", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", String(largeBoardFixture.firstPage.edges), { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-selection-json", "[]");
    await expect(createRule).toBeDisabled();
    const earlier = await focusBoardOutlineOption(board, "n001");
    await earlier.press("Space");
    await expect(board).toHaveAttribute("data-board-selection-json", JSON.stringify(["n001"]));
    await expect(board).toHaveAttribute("data-board-guest-selection-json", JSON.stringify(["n001"]), { timeout: 120_000 });
    await next.click();
    await expect(label).toHaveText("Page 2 of 2", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-selection-json", JSON.stringify([lastId]), { timeout: 120_000 });
    await previous.click();
    await expect(label).toHaveText("Page 1 of 2", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-selection-json", JSON.stringify(["n001"]), { timeout: 120_000 });
    const replacement = await focusBoardOutlineOption(board, "n002");
    await replacement.press("Enter");
    await expect(board).toHaveAttribute("data-board-selection-json", JSON.stringify(["n002"]));
    await expect(board).toHaveAttribute("data-board-guest-selection-json", JSON.stringify(["n002"]), { timeout: 120_000 });
    await next.click();
    await expect(label).toHaveText("Page 2 of 2", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-selection-json", "[]", { timeout: 120_000 });
    expect(await revision()).toBe(importedRevision);
    const { bytes } = await downloadWorkingGraph(page);
    const data = JSON.parse(bytes.toString("utf8")) as { graph: { nodes: { id: { value: string }, width: number, height: number }[], edges: { id: { value: string }, source: { value: string }, target: { value: string }, sourcePort: string, targetPort: string }[] } };
    expect(data.graph.nodes).toHaveLength(largeBoardFixture.nodes);
    expect(data.graph.edges).toHaveLength(largeBoardFixture.nodes + 2);
    const closing = data.graph.edges.filter(edge => edge.source.value === lastId && edge.target.value === "n000");
    expect(closing.map(edge => edge.id.value)).toContain(largeBoardFixture.parallelId);
    expect(closing).toHaveLength(2);
    expect(data.graph.edges.find(edge => edge.id.value === largeBoardFixture.loopId)).toMatchObject({
      source: { value: lastId }, target: { value: lastId }, sourcePort: "o0", targetPort: "i0",
    });
    await expect(board).toHaveAttribute("data-board-edges", String(largeBoardFixture.secondPage.edges), { timeout: 120_000 });
    const readCamera = async () => JSON.parse((await board.getAttribute("data-board-camera-json"))!) as { x: number, y: number, zoom: number };
    const originalCamera = await readCamera();
    const canvas = board.locator("canvas[aria-label]");
    await canvas.hover();
    await page.mouse.wheel(0, -180);
    await expect.poll(async () => (await readCamera()).zoom, { timeout: 30_000 }).toBeGreaterThan(originalCamera.zoom);
    await page.locator('[data-ui-node-key="trinity.rewriting.before.frame-page"]').click();
    const nodeById = new Map(data.graph.nodes.map(node => [node.id.value, node]));
    const bounds = Object.entries(positions).map(([id, [x, y]]) => {
      const node = nodeById.get(id);
      const width = node?.width && node.width > 0 ? node.width : 120;
      const height = node?.height && node.height > 0 ? node.height : 48;
      return { left: x - width / 2, right: x + width / 2, top: y - height / 2, bottom: y + height / 2 };
    });
    const left = Math.min(...bounds.map(node => node.left));
    const right = Math.max(...bounds.map(node => node.right));
    const top = Math.min(...bounds.map(node => node.top));
    const bottom = Math.max(...bounds.map(node => node.bottom));
    const frameZoom = Math.max(0.05, Math.min(1, 360 / (right - left), 200 / (bottom - top)));
    await expect.poll(readCamera, { timeout: 30_000 }).toMatchObject({ x: (left + right) / 2, y: (top + bottom) / 2, zoom: frameZoom });
    await previous.click();
    await expect(label).toHaveText("Page 1 of 2");
    const retainedNode = await focusBoardOutlineOption(board, "n001");
    await retainedNode.press("Enter");
    await expect(board).toHaveAttribute("data-board-guest-selection-json", JSON.stringify(["n001"]), { timeout: 120_000 });
    await next.click();
    await expect(label).toHaveText("Page 2 of 2");
    const visibleLoop = await focusBoardOutlineOption(board, largeBoardFixture.loopId);
    await visibleLoop.press("Space");
    await expect(board).toHaveAttribute("data-board-guest-selection-json", JSON.stringify([largeBoardFixture.loopId]), { timeout: 120_000 });
    await visibleLoop.press("Delete");
    await expect(board).toHaveAttribute("data-board-edges", String(largeBoardFixture.secondPage.edges - 1), { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-nodes", String(largeBoardFixture.secondPage.nodes));
    await expect.poll(revision, { timeout: 120_000 }).toBeGreaterThan(importedRevision);
    await previous.click();
    await expect(label).toHaveText("Page 1 of 2");
    await expect(board).toHaveAttribute("data-board-selection-json", JSON.stringify(["n001"]), { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", String(largeBoardFixture.firstPage.edges));
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Undo", exact: true }).click();
    await next.click();
    await expect(label).toHaveText("Page 2 of 2");
    await expect(board).toHaveAttribute("data-board-edges", String(largeBoardFixture.secondPage.edges), { timeout: 120_000 });
    await focusBoardOutlineOption(board, largeBoardFixture.loopId);
    const smallGraph = Buffer.from(await Bun.file(new URL("./cycle.graphml", import.meta.url)).arrayBuffer());
    await importGraphMl("cycle.graphml", smallGraph);
    await expect(board).toHaveAttribute("data-board-nodes", "3", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", "2");
    await expect(label).toHaveCount(0);
    await importGraphMl("large-board.graphml", largeGraph);
    await expect(board).toHaveAttribute("data-board-edges", String(largeBoardFixture.firstPage.edges), { timeout: 120_000 });
    await expect(label).toHaveText("Page 1 of 2");
  } finally {
    await context.close();
    await browser.close();
  }
}, 480_000);

smoke("a large visible Board selection deletes once and restores with one Undo", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Graph…", exact: true }).click()]);
    await chooser.setFiles({ name: "bulk-delete.graphml", mimeType: "application/graphml+xml", buffer: Buffer.from(bulkDeleteGraphMl()) });
    const board = page.locator('.semio-board-2d-host[data-surface-id="trinity.rewriting.before"]');
    if (!(await board.isVisible())) await page.getByRole("tab", { name: "Before", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-nodes", "3", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", String(bulkDeleteFixture.edgeCount), { timeout: 120_000 });
    const canvas = board.locator("canvas[tabindex='0']");
    const rectangle = await board.evaluate(element => {
      const canvas = element.querySelector("canvas")!;
      const rect = canvas.getBoundingClientRect();
      const camera = JSON.parse(element.getAttribute("data-board-camera-json")!) as { x: number; y: number; zoom: number };
      const world = (x: number, y: number) => ({ x: rect.left + rect.width / 2 + (x - camera.x) * camera.zoom, y: rect.top + rect.height / 2 + (y - camera.y) * camera.zoom });
      const start = world(260, -110), end = world(-260, 110);
      if ([start, end].some(point => point.x < rect.left || point.x > rect.right || point.y < rect.top || point.y > rect.bottom)) throw new Error("Bulk marquee does not fit the visible Board");
      return { start, end };
    });
    await page.mouse.move(rectangle.start.x, rectangle.start.y);
    await page.mouse.down();
    await page.mouse.move(rectangle.end.x, rectangle.end.y, { steps: 20 });
    await page.mouse.up();
    const edgeIds = bulkDeleteEdgeIds();
    await expect.poll(async () => {
      const ids = JSON.parse(await board.getAttribute("data-board-guest-selection-json") ?? "[]") as string[];
      return ids.includes("a") && ids.includes("b") && !ids.includes("keep") && edgeIds.every(id => ids.includes(id));
    }, { timeout: 120_000 }).toBe(true);
    const oldRows = edgeIds.map(id => ({ name: "edgeDelete", payload: { id } }));
    expect(Buffer.byteLength(JSON.stringify(oldRows))).toBe(bulkDeleteFixture.legacyEventBytes);
    expect(bulkDeleteFixture.legacyEventBytes).toBeGreaterThan(32 * 1024);
    const selectionRow = { name: "select", payload: { ids: ["a", "b", ...edgeIds], anchorIds: [], exitHighlightIds: [], gestureMergeMode: "replace" } };
    expect(Buffer.byteLength(JSON.stringify(selectionRow))).toBe(bulkDeleteFixture.selectionEventBytes);
    expect(bulkDeleteFixture.selectionEventBytes).toBeGreaterThan(bulkDeleteFixture.selectionRouteThreshold);
    await canvas.focus();
    await canvas.press("Delete");
    await expect(board).toHaveAttribute("data-board-nodes", "1", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", "0", { timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    const after = JSON.parse((await downloadWorkingGraph(page)).bytes.toString("utf8")) as { graph: { nodes: { id: { value: string } }[]; edges: { id: { value: string } }[] } };
    expect(after.graph.nodes.map(node => node.id.value)).toEqual(["keep"]);
    expect(after.graph.edges).toEqual([]);
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Undo", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-nodes", "3", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", String(bulkDeleteFixture.edgeCount), { timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    const restored = JSON.parse((await downloadWorkingGraph(page)).bytes.toString("utf8")) as { graph: { nodes: { id: { value: string } }[]; edges: { id: { value: string }; source: { value: string }; target: { value: string } }[] } };
    expect(restored.graph.nodes.map(node => node.id.value).sort()).toEqual([...bulkDeleteFixture.nodeIds].sort());
    expect(restored.graph.edges.map(edge => edge.id.value).sort()).toEqual(edgeIds);
    expect(restored.graph.edges.every(edge => edge.source.value === "a" && edge.target.value === "b")).toBe(true);
  } finally {
    await context.close();
    await browser.close();
  }
}, 480_000);

smoke("large rule selections delete and undo on Find and Replace", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Graph…", exact: true }).click()]);
    await chooser.setFiles({ name: "bulk-delete.graphml", mimeType: "application/graphml+xml", buffer: Buffer.from(bulkDeleteGraphMl()) });
    const before = page.locator('.semio-board-2d-host[data-surface-id="trinity.rewriting.before"]');
    if (!(await before.isVisible())) await page.getByRole("tab", { name: "Before", exact: true }).click();
    await expect(before).toHaveAttribute("data-board-nodes", "3", { timeout: 120_000 });
    await expect(before).toHaveAttribute("data-board-edges", String(bulkDeleteFixture.edgeCount), { timeout: 120_000 });
    const points = await before.evaluate(element => {
      const rect = element.querySelector("canvas")!.getBoundingClientRect();
      const camera = JSON.parse(element.getAttribute("data-board-camera-json")!) as { x: number; y: number; zoom: number };
      const positions = JSON.parse(element.getAttribute("data-board-positions-json")!) as Record<string, [number, number]>;
      return ["a", "b"].map(id => ({ x: rect.left + rect.width / 2 + (positions[id]![0] - camera.x) * camera.zoom, y: rect.top + rect.height / 2 + (positions[id]![1] - camera.y) * camera.zoom }));
    });
    await page.mouse.click(points[0]!.x, points[0]!.y);
    const modifier = process.platform === "darwin" ? "Meta" : "Control";
    await page.keyboard.down(modifier);
    try { await page.mouse.click(points[1]!.x, points[1]!.y); }
    finally { await page.keyboard.up(modifier); }
    await expect.poll(async () => {
      const ids = JSON.parse(await before.getAttribute("data-board-guest-selection-json") ?? "[]") as string[];
      return ids.includes("a") && ids.includes("b") && !ids.includes("keep");
    }, { timeout: 120_000 }).toBe(true);
    await before.locator("xpath=ancestor::*[@data-ui-node-key='trinity-rewriting.before.body'][1]").getByRole("button", { name: "Create rule from selection", exact: true }).click();
    const expectedEdges = Array.from({ length: bulkDeleteFixture.edgeCount }, (_, index) => index === 0 ? "e" : "e" + (index + 1));
    const expectedNodes = ["p", "p2"];
    for (const [side, tab] of [["lhs", "Rule: find"], ["rhs", "Rule: replace"]]) {
      const board = page.locator('.semio-board-2d-host[data-surface-id="trinity.rewriting.' + side + '"]');
      if (!(await board.isVisible())) await page.getByRole("tab", { name: tab, exact: true }).first().click();
      await expect(board).toHaveAttribute("data-board-nodes", "2", { timeout: 120_000 });
      await expect(board).toHaveAttribute("data-board-edges", String(expectedEdges.length), { timeout: 120_000 });
      const canvas = board.locator("canvas[tabindex='0']");
      const rectangle = await board.evaluate((element, ids) => {
        const rect = element.querySelector("canvas")!.getBoundingClientRect();
        const camera = JSON.parse(element.getAttribute("data-board-camera-json")!) as { x: number; y: number; zoom: number };
        const positions = JSON.parse(element.getAttribute("data-board-positions-json")!) as Record<string, [number, number]>;
        const rows = ids.map(id => positions[id]!);
        if (rows.some(row => !row)) throw new Error("Rule node positions are missing");
        const world = (x: number, y: number) => ({ x: rect.left + rect.width / 2 + (x - camera.x) * camera.zoom, y: rect.top + rect.height / 2 + (y - camera.y) * camera.zoom });
        const start = world(Math.max(...rows.map(row => row[0])) + 110, Math.min(...rows.map(row => row[1])) - 110);
        const end = world(Math.min(...rows.map(row => row[0])) - 110, Math.max(...rows.map(row => row[1])) + 110);
        if ([start, end].some(point => point.x < rect.left || point.x > rect.right || point.y < rect.top || point.y > rect.bottom)) throw new Error("Rule marquee does not fit the visible Board");
        return { start, end };
      }, expectedNodes);
      await page.mouse.move(rectangle.start.x, rectangle.start.y);
      await page.mouse.down();
      await page.mouse.move(rectangle.end.x, rectangle.end.y, { steps: 20 });
      await page.mouse.up();
      await expect.poll(async () => {
        const ids = JSON.parse(await board.getAttribute("data-board-guest-selection-json") ?? "[]") as string[];
        return [...expectedNodes, ...expectedEdges].every(id => ids.includes(id));
      }, { timeout: 120_000 }).toBe(true);
      await canvas.focus();
      await canvas.press("Shift+F10");
      const compactDelete = page.locator('[role="menuitem"][data-menu-action="deleteRuleSelection"]');
      await expect(compactDelete).toBeVisible({ timeout: 120_000 });
      await expect(compactDelete).toBeEnabled();
      await compactDelete.click();
      await expect(board).toHaveAttribute("data-board-nodes", "0", { timeout: 120_000 });
      await expect(board).toHaveAttribute("data-board-edges", "0", { timeout: 120_000 });
      await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
      await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
      await page.getByRole("menuitem", { name: "Undo", exact: true }).click();
      await expect(board).toHaveAttribute("data-board-nodes", "2", { timeout: 120_000 });
      await expect(board).toHaveAttribute("data-board-edges", String(expectedEdges.length), { timeout: 120_000 });
      await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
      await page.mouse.move(rectangle.start.x, rectangle.start.y);
      await page.mouse.down();
      await page.mouse.move(rectangle.end.x, rectangle.end.y, { steps: 20 });
      await page.mouse.up();
      await expect.poll(async () => {
        const ids = JSON.parse(await board.getAttribute("data-board-guest-selection-json") ?? "[]") as string[];
        return [...expectedNodes, ...expectedEdges].every(id => ids.includes(id));
      }, { timeout: 120_000 }).toBe(true);
    }
  } finally {
    await context.close();
    await browser.close();
  }
}, 900_000);

smoke("an imported directed cycle can be matched and rewritten", async () => {
  const authoredPositions = { a: [-145, -65], b: [0, 110], c: [145, -65] };
  const rulePositions = [[0, 0], [145, 175], [290, 0]];
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    const apply = page.getByRole("button", { name: "Apply to graph", exact: true });
    await expect(apply).toBeVisible({ timeout: 120_000 });
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Graph…", exact: true }).click()]);
    await chooser.setFiles({ name: "cycle-rewrite.graphml", mimeType: "application/graphml+xml", buffer: Buffer.from(await Bun.file(new URL("./cycle-rewrite.graphml", import.meta.url)).arrayBuffer()) });
    const beforeBoards = page.locator('[data-surface-id="trinity.rewriting.before"][data-board-nodes]');
    if (!(await beforeBoards.isVisible())) await page.getByRole("tab", { name: "Before", exact: true }).click();
    await expect(beforeBoards).toHaveAttribute("data-window-instance-id", /.+/u, { timeout: 120_000 });
    const originalWindow = (await beforeBoards.getAttribute("data-window-instance-id"))!;
    const board = beforeBoards.and(page.locator(`[data-window-instance-id=${JSON.stringify(originalWindow)}]`));
    await expect(board).toHaveAttribute("data-board-nodes", "3", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", "3", { timeout: 120_000 });
    await expect.poll(async () => JSON.parse(await board.getAttribute("data-board-positions-json") ?? "{}"), { timeout: 120_000 }).toMatchObject(authoredPositions);
    const points = await board.evaluate(element => {
      const box = element.getBoundingClientRect();
      const camera = JSON.parse(element.getAttribute("data-board-camera-json")!);
      const positions = JSON.parse(element.getAttribute("data-board-positions-json")!) as Record<string, [number, number]>;
      return ["a", "b", "c"].map(id => ({
        x: box.left + (positions[id]![0] - camera.x) * camera.zoom + box.width / 2,
        y: box.top + (positions[id]![1] - camera.y) * camera.zoom + box.height / 2,
      }));
    });
    await page.mouse.click(points[0]!.x, points[0]!.y);
    const modifier = process.platform === "darwin" ? "Meta" : "Control";
    await page.keyboard.down(modifier);
    try {
      for (const point of points.slice(1)) await page.mouse.click(point.x, point.y);
    } finally {
      await page.keyboard.up(modifier);
    }
    await expect.poll(async () => (await board.getAttribute("data-board-selection-json")) ?? "", { timeout: 30_000 }).toMatch(/(?=.*"a")(?=.*"b")(?=.*"c")/u);
    await page.keyboard.press("ControlOrMeta+Shift+N");
    await expect(beforeBoards).toHaveCount(2, { timeout: 120_000 });
    const sibling = beforeBoards.and(page.locator(`:not([data-window-instance-id=${JSON.stringify(originalWindow)}])`));
    await expect(sibling).toHaveAttribute("data-board-snapshot-parsed", "true", { timeout: 120_000 });
    await expect(sibling).toHaveAttribute("data-board-selection-json", "[]");
    await (await focusBoardOutlineOption(sibling, "b")).press("Enter");
    await expect(sibling).toHaveAttribute("data-board-selection-json", JSON.stringify(["b"]));
    await expect(board).toHaveAttribute("data-board-selection-json", /(?=.*"a")(?=.*"b")(?=.*"c")/u);
    const originalBody = board.locator("xpath=ancestor::*[@data-ui-node-key='trinity-rewriting.before.body'][1]");
    await originalBody.getByRole("button", { name: "Create rule from selection", exact: true }).click();
    const show = async (side: string, tab: string) => {
      const surface = side === "before" ? board : page.locator(`.semio-board-2d-host[data-surface-id="trinity.rewriting.${side}"]`);
      if (!(await surface.isVisible())) await page.getByRole("tab", { name: tab, exact: true }).first().click();
      await expect(surface).toHaveAttribute("data-board-snapshot-parsed", "true", { timeout: 120_000 });
      return surface;
    };
    const positionRows = async (surface: Locator) => {
      const positions = JSON.parse(await surface.getAttribute("data-board-positions-json") ?? "{}") as Record<string, [number, number]>;
      return Object.values(positions).sort(([a], [b]) => a - b);
    };
    const rhs = await show("rhs", "Rule: replace");
    await expect(rhs).toHaveAttribute("data-board-edges", "3", { timeout: 120_000 });
    await expect.poll(() => positionRows(rhs), { timeout: 120_000 }).toEqual(rulePositions);
    await expect(rhs.locator(".semio-board-2d-annotations").getByText(/: Closing(?: · .+)?$/u)).toBeVisible({ timeout: 120_000 });
    const lhs = await show("lhs", "Rule: find");
    await expect(lhs).toHaveAttribute("data-board-edges", "3", { timeout: 120_000 });
    await expect.poll(() => positionRows(lhs), { timeout: 120_000 }).toEqual(rulePositions);
    const closing = lhs.locator(".semio-board-2d-annotations").getByText(/: Closing(?: · .+)?$/u);
    await expect(closing).toBeVisible({ timeout: 120_000 });
    const midpoint = await closing.boundingBox();
    if (!midpoint) throw new Error("The closing edge has no visible midpoint");
    await page.mouse.click(midpoint.x + midpoint.width / 2, midpoint.y + midpoint.height / 2);
    const removeRole = page.locator('[data-ui-node-key="trinity-rewriting.lhs.role.delete"]');
    await expect(removeRole).toBeEnabled({ timeout: 30_000 });
    await removeRole.click();
    await expect(closing).toHaveText(/: Closing · deleted:/iu, { timeout: 30_000 });
    await show("rhs", "Rule: replace");
    await expect(rhs).toHaveAttribute("data-board-edges", "2", { timeout: 120_000 });
    await expect.poll(() => positionRows(rhs), { timeout: 120_000 }).toEqual(rulePositions);
    await show("before", "Before");
    await expect(board).toHaveAttribute("data-board-edges", "3");
    await expect(originalBody.getByText("1 match", { exact: true })).toBeVisible({ timeout: 120_000 });
    const after = await show("after", "After");
    await expect(after).toHaveAttribute("data-board-edges", "2", { timeout: 120_000 });
    await expect.poll(async () => JSON.parse(await after.getAttribute("data-board-positions-json") ?? "{}"), { timeout: 120_000 }).toEqual(authoredPositions);
    await expect(after.locator(".semio-board-2d-annotations").getByText(/^Feed line(?: · .+)?$/u)).toBeVisible({ timeout: 120_000 });
    await expect(after.locator(".semio-board-2d-annotations").getByText(/^Closing(?: · .+)?$/u)).toHaveCount(0);
    await expect(apply).toBeEnabled({ timeout: 120_000 });
    await apply.click();
    await show("before", "Before");
    await expect(board).toHaveAttribute("data-board-edges", "2", { timeout: 120_000 });
    await expect(sibling).toHaveAttribute("data-board-edges", "2", { timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    const { bytes } = await downloadWorkingGraph(page);
    const { graph } = JSON.parse(bytes.toString("utf8")) as {
      graph: {
        nodes: { id: { value: string } }[];
        edges: { id: { value: string }; source: { value: string }; target: { value: string }; sourcePort: string; targetPort: string; label?: string }[];
      };
    };
    expect(graph.nodes.map(node => node.id.value).sort()).toEqual(["a", "b", "c"]);
    expect(graph.edges.map(edge => [edge.id.value, edge.source.value, edge.sourcePort, edge.target.value, edge.targetPort].join("/")).sort()).toEqual(["ab/a/out/b/in", "bc/b/out/c/in"]);
    expect(graph.edges.find(edge => edge.id.value === "ab")?.label).toBe("Feed line");
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("graph property matches distinguish exact long integers", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    const apply = page.getByRole("button", { name: "Apply to graph", exact: true });
    await expect(apply).toBeVisible({ timeout: 120_000 });
    const fixture = await Bun.file(new URL("./exact-property.graphml", import.meta.url)).text();
    const importGraph = async (xml: string) => {
      await page.getByRole("menuitem", { name: "File", exact: true }).click();
      const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Graph…", exact: true }).click()]);
      await chooser.setFiles({ name: "exact-property.graphml", mimeType: "application/graphml+xml", buffer: Buffer.from(xml) });
    };
    await importGraph(fixture);
    const board = page.locator('[data-surface-id="trinity.rewriting.before"][data-board-nodes]');
    if (!(await board.isVisible())) await page.getByRole("tab", { name: "Before", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-nodes", "2", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", "1", { timeout: 120_000 });
    const condition = page.getByRole("textbox", { name: "Condition", exact: true });
    if (!(await condition.isVisible())) await page.getByRole("tab", { name: "Parameters", exact: true }).click();
    await condition.fill("a.serial = a.serial");
    await condition.press("Enter");
    await expect(page.getByText("1 match", { exact: true })).toBeVisible({ timeout: 120_000 });
    await condition.fill("a.serial = b.serial");
    await condition.press("Enter");
    await expect(page.getByText("No match. Change the rule or the graph.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(apply).toBeDisabled();
    await importGraph(fixture.replace("9007199254740993", "9007199254740992"));
    await expect(page.getByText("1 match", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(page.getByText('Node a · property label = "nakagin-core"', { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(apply).toBeEnabled({ timeout: 120_000 });
    await apply.click();
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    const { bytes } = await downloadWorkingGraph(page);
    const { graph } = JSON.parse(bytes.toString("utf8")) as { graph: { nodes: { id: { value: string } }[] } };
    const changed = graph.nodes.find(node => node.id.value === "a");
    expect(changed).toBeDefined();
    expect(JSON.stringify(changed)).toContain("nakagin-core");
    expect(JSON.stringify(changed)).toContain("9007199254740992");
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("the release edits and restores the rule and working graph", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US" });
  try {
    const page = await context.newPage();
    const started = Date.now();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    const readyMs = Date.now() - started;
    await expect(page.getByText("2 matches", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    const coldPreviewReadyMs = Date.now() - started;
    await expect(page.locator('[data-ui-node-key="trinity-rewriting.after.status"]')).toHaveAttribute("aria-live", "polite");
    const transferBytes = await page.evaluate(() => performance.getEntriesByType("resource").reduce((sum, entry) => sum + (entry as PerformanceResourceTiming).transferSize, 0) + ((performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined)?.transferSize ?? 0));
    const beforeApply = await page.evaluate(durableBrowserDocumentRevision);
    expect(beforeApply).toBeGreaterThan(0);
    const applyStarted = Date.now();
    await page.getByRole("button", { name: "Apply to graph", exact: true }).click();
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    await expect.poll(() => page.evaluate(durableBrowserDocumentRevision), { timeout: 120_000 }).toBeGreaterThan(beforeApply);
    const applyToCheckpointMs = Date.now() - applyStarted;
    const beforeAdd = await page.evaluate(durableBrowserDocumentRevision);
    const add = page.getByRole("button", { name: "Add rule node", exact: true }).first();
    await add.focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("button", { name: /^n: any kind, node/ }).first()).toBeVisible();
    await expect.poll(() => page.evaluate(durableBrowserDocumentRevision), { timeout: 120_000 }).toBeGreaterThan(beforeAdd);
    const reloadStarted = Date.now();
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: /^n: any kind, node/ }).first()).toBeVisible({ timeout: 120_000 });
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    console.info(JSON.stringify({
      release: address,
      coldEditorReadyMs: readyMs,
      coldPreviewReadyMs,
      observedTransferBytes: transferBytes,
      applyToCheckpointMs,
      reloadToRestoredPreviewMs: Date.now() - reloadStarted,
      browser: browser.version(),
      locale: "en-US",
    }));
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("catalogue drops edit only their target board", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    await page.getByRole("tab", { name: "Catalogue", exact: true }).click();
    const piece = page.locator('[data-tree-window-key="trinity-catalogue.nodes"]').getByRole("treeitem", { name: "Piece", exact: true });
    await expect(piece).toBeVisible();
    const boardFor = (id: string) => page.locator(`[data-surface-id="trinity.rewriting.${id}"][data-board-nodes]`);
    const show = async (id: string, tab: string) => {
      const board = boardFor(id);
      if (!(await board.isVisible())) await page.getByRole("tab", { name: tab, exact: true }).click();
      await expect(board).toBeVisible({ timeout: 120_000 });
      return board;
    };
    const working = await show("before", "Before");
    const workingCount = Number(await working.getAttribute("data-board-nodes"));
    const rule = await show("lhs", "Rule: find");
    const ruleCount = Number(await rule.getAttribute("data-board-nodes"));
    const drop = async (id: string, tab: string, x: number, y: number) => {
      const board = await show(id, tab);
      const before = JSON.parse(await board.getAttribute("data-board-positions-json") ?? "{}");
      const position = await board.evaluate((element, point) => {
        const box = element.getBoundingClientRect();
        const camera = JSON.parse(element.getAttribute("data-board-camera-json")!);
        return { x: (point.x - camera.x) * camera.zoom + box.width / 2, y: (point.y - camera.y) * camera.zoom + box.height / 2 };
      }, { x, y });
      await piece.dragTo(board, { targetPosition: position });
      await expect.poll(async () => {
        const next = JSON.parse(await board.getAttribute("data-board-positions-json") ?? "{}");
        return Object.keys(next).filter(key => !(key in before)).some(key => Math.abs(next[key][0] - x) < 1 && Math.abs(next[key][1] - y) < 1);
      }, { timeout: 120_000 }).toBe(true);
    };
    const history = async (name: "Undo" | "Redo") => {
      await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
      await page.getByRole("menuitem", { name, exact: true }).click();
    };
    await drop("before", "Before", 20, 20);
    await expect(working).toHaveAttribute("data-board-nodes", String(workingCount + 1), { timeout: 120_000 });
    await expect(await show("lhs", "Rule: find")).toHaveAttribute("data-board-nodes", String(ruleCount));
    await history("Undo");
    await expect(await show("before", "Before")).toHaveAttribute("data-board-nodes", String(workingCount), { timeout: 120_000 });
    await history("Redo");
    await expect(working).toHaveAttribute("data-board-nodes", String(workingCount + 1), { timeout: 120_000 });
    await drop("lhs", "Rule: find", 20, 20);
    await expect(rule).toHaveAttribute("data-board-nodes", String(ruleCount + 1), { timeout: 120_000 });
    await expect(await show("before", "Before")).toHaveAttribute("data-board-nodes", String(workingCount + 1));
    await history("Undo");
    await expect(await show("lhs", "Rule: find")).toHaveAttribute("data-board-nodes", String(ruleCount), { timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(await show("before", "Before")).toHaveAttribute("data-board-nodes", String(workingCount + 1), { timeout: 120_000 });
    await expect(await show("lhs", "Rule: find")).toHaveAttribute("data-board-nodes", String(ruleCount), { timeout: 120_000 });
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("the catalogue changes the example and its live preview by pointer and keyboard", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    const demoPreview = page.getByText("Finished after 1 step.", { exact: true });
    const apply = page.getByRole("button", { name: "Apply to graph", exact: true });
    const emptyRule = page.locator('[data-ui-node-key="trinity-rewriting.lhs.hint"]');
    const catalogue = page.getByRole("tab", { name: "Catalogue", exact: true });
    const examples = page.locator('[data-tree-window-key="trinity-catalogue.examples"]');
    const openCatalogue = async (edge: "first" | "last") => {
      if (await catalogue.getAttribute("aria-selected") !== "true") await catalogue.click();
      await examples.scrollIntoViewIfNeeded();
      await examples.evaluate((tree, edge) => {
        const panel = tree.closest<HTMLElement>('[data-slot="scroll-area"]');
        if (!panel) throw new Error("Catalogue scroll area is missing");
        const rows = tree.getBoundingClientRect();
        const viewport = panel.getBoundingClientRect();
        panel.scrollTop += edge === "first" ? rows.top - viewport.top : rows.bottom - viewport.bottom;
      }, edge);
    };

    await expect(demoPreview).toBeVisible({ timeout: 120_000 });
    await expect(apply).toBeEnabled();
    await openCatalogue("last");
    await examples.getByRole("treeitem", { name: "Blank rule", exact: true }).click();
    await expect(emptyRule).toBeVisible({ timeout: 120_000 });
    await expect(page.locator('[data-ui-node-key="trinity-rewriting.after.status"]')).toHaveText(/^Finished after 0 steps\./u, { timeout: 120_000 });
    await expect(apply).toBeDisabled();

    await openCatalogue("first");
    await examples.getByRole("treeitem", { name: "Demo", exact: true }).press("Enter");
    await expect(emptyRule).toHaveCount(0, { timeout: 120_000 });
    await expect(demoPreview).toBeVisible({ timeout: 120_000 });
    await expect(page.getByText("2 matches", { exact: true })).toBeVisible();
    await expect(apply).toBeEnabled();
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("the German mobile editor opens its compact menu from the keyboard", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "de-DE", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  try {
    const page = await context.newPage();
    const errors: Error[] = [];
    page.on("pageerror", (error) => errors.push(error));
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Regelknoten hinzufügen", exact: true })).toBeVisible({ timeout: 120_000 });
    await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0);
    const menu = page.getByRole("button", { name: "Menü", exact: true });
    await page.keyboard.press(useWebKit && process.platform === "darwin" ? "Alt+Tab" : "Tab");
    await expect(menu).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(menu).toHaveAttribute("aria-expanded", "true");
    await page.keyboard.press("Escape");
    await expect(menu).toHaveAttribute("aria-expanded", "false");
    await expect(menu).toBeFocused();
    await page.getByRole("tab", { name: "Nachher", exact: true }).click();
    await expect(page.getByText("Nach 1 Schritt beendet.", { exact: true })).toBeVisible({ timeout: 120_000 });
    expect(errors).toEqual([]);
  } finally {
    await context.close();
    await browser.close();
  }
}, 180_000);

smoke("a stalled packed download can be cancelled and retried", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US" });
  let release!: () => void;
  const hold = new Promise<void>((resolve) => { release = resolve; });
  let stalled = true;
  let heldRequests = 0;
  try {
    const page = await context.newPage();
    await page.route((url) => /\.wasm\.gz\.\d+$/u.test(url.pathname), async (route) => {
      if (!stalled) { await route.continue(); return; }
      heldRequests += 1;
      await hold;
      await route.abort().catch(() => undefined);
    });
    await page.goto(address!, { waitUntil: "commit" });
    const notice = page.locator("[data-semio='packed-load']");
    const cancel = notice.getByRole("button", { name: "Cancel", exact: true });
    await expect(cancel).toBeVisible({ timeout: 120_000 });
    await expect.poll(() => heldRequests).toBeGreaterThan(0);
    await cancel.click();
    await expect(notice.getByRole("alert")).toHaveText("Loading was cancelled.");
    stalled = false;
    release();
    await notice.getByRole("button", { name: "Try again", exact: true }).click();
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(notice).toHaveCount(0);
  } finally {
    release();
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("undo and redo restore the applied working graph", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US" });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await page.getByRole("button", { name: "Apply to graph", exact: true }).click();
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Undo", exact: true }).click();
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(page.getByText("2 matches", { exact: true })).toBeVisible();
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Redo", exact: true }).click();
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(page.getByRole("alert")).toHaveCount(0);
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("history announces and accepts a remapped Undo shortcut", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US" });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await page.getByRole("button", { name: "Apply to graph", exact: true }).click();
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });

    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await page.keyboard.press("Shift+Slash");
    await page.getByRole("searchbox", { name: "Search shortcuts", exact: true }).fill("Undo");
    const capture = page.locator('[data-keybinding-capture="undo"]');
    await capture.click();
    await capture.press("Control+Alt+K");

    await page.getByRole("tab", { name: "History", exact: true }).click();
    const undo = page.locator('[data-ui-node-key="framework.history.undo.run"]');
    await expect(undo).toBeEnabled();
    await expect(undo).toHaveAttribute("aria-keyshortcuts", "Control+Alt+K");
    await undo.press("Control+Alt+K");
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("the working graph survives export and import", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    const { bytes, filename } = await downloadWorkingGraph(page);
    expect(bytes.length).toBeGreaterThan(0);
    await page.getByRole("button", { name: "Apply to graph", exact: true }).click();
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Graph…", exact: true }).click()]);
    await chooser.setFiles({ name: filename, mimeType: "application/json", buffer: bytes });
    await expect(page.getByText("2 matches", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(page.getByText("2 matches", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("an archived document imports independently after the original is edited", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("menuitem", { name: "Export Document", exact: true }).click()]);
    const chunks: Buffer[] = [];
    for await (const chunk of await download.createReadStream()) chunks.push(Buffer.from(chunk));
    const bytes = Buffer.concat(chunks);
    expect(bytes.length).toBeGreaterThan(0);
    await page.getByRole("button", { name: "Add rule node", exact: true }).first().click();
    const added = page.getByRole("button", { name: /^n: any kind, node/ }).first();
    await expect(added).toBeVisible();
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    const documents = page.locator('[data-semio-document-library]');
    const showDocuments = async () => {
      if (await documents.isVisible()) return;
      await page.getByRole("menuitem", { name: "File", exact: true }).click();
      await page.getByRole("menuitem", { name: "Documents in this browser…", exact: true }).click();
      await expect(documents).toBeVisible({ timeout: 120_000 });
    };
    await showDocuments();
    const rows = documents.locator("li[data-semio-document-id]");
    await expect(rows).toHaveCount(1);
    const originalId = await rows.first().getAttribute("data-semio-document-id");
    expect(originalId).toBeTruthy();
    await rows.first().locator('[data-semio-action="rename"]').click();
    await rows.first().getByRole("textbox", { name: "Name" }).fill("Original edited");
    await rows.first().getByRole("button", { name: "Apply name", exact: true }).click();
    await expect(rows.first().getByRole("button", { name: "Open “Original edited”", exact: true })).toBeVisible();
    await documents.getByRole("button", { name: "Back to the document", exact: true }).click();
    await expect(documents).toHaveCount(0, { timeout: 120_000 });
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Document…", exact: true }).click()]);
    await chooser.setFiles({ name: download.suggestedFilename(), mimeType: "application/octet-stream", buffer: bytes });
    await expect(added).toHaveCount(0, { timeout: 120_000 });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await Promise.race([
      page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout: 120_000 }),
      page.getByText("This document could not be opened completely", { exact: true }).waitFor({ state: "visible", timeout: 120_000 }).then(() => { throw new Error("Imported document could not be opened completely"); }),
    ]);
    await expect(page.getByRole("alert")).toHaveCount(0);
    await showDocuments();
    await expect(rows).toHaveCount(2, { timeout: 120_000 });
    const ids = await rows.evaluateAll(elements => elements.map(element => element.getAttribute("data-semio-document-id")));
    expect(ids.every(Boolean)).toBe(true);
    expect(new Set(ids).size).toBe(2);
    expect(ids).toContain(originalId);
    const copyId = ids.find(id => id !== originalId)!;
    const original = rows.filter({ hasText: "Original edited" });
    const copy = documents.locator('li[data-semio-document-id="' + copyId + '"]');
    await expect(original).toHaveCount(1);
    await copy.locator('[data-semio-action="rename"]').click();
    await copy.getByRole("textbox", { name: "Name" }).fill("Archive copy");
    await copy.getByRole("button", { name: "Apply name", exact: true }).click();
    await expect(copy.getByRole("button", { name: "Open “Archive copy”", exact: true })).toBeVisible();
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(added).toHaveCount(0);
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    await showDocuments();
    await expect(documents.getByText("Original edited", { exact: true })).toBeVisible();
    await expect(documents.getByText("Archive copy", { exact: true })).toBeVisible();
    await original.locator('[data-semio-action="open"]').click();
    await expect(documents).toHaveCount(0, { timeout: 120_000 });
    await expect(added).toBeVisible({ timeout: 120_000 });
    await showDocuments();
    await copy.locator('[data-semio-action="open"]').click();
    await expect(documents).toHaveCount(0, { timeout: 120_000 });
    await expect(added).toHaveCount(0, { timeout: 120_000 });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(added).toHaveCount(0);
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    await expect(page.getByRole("alert")).toHaveCount(0);
  } finally {
    await context.close();
    await browser.close();
  }
}, 600_000);

smoke("two browser documents retain independent edits and history after switching and reload", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US" });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    const documents = page.locator('[data-semio-document-library]');
    const saved = page.locator('[data-semio-save-state="saved"]');
    const added = page.getByRole("button", { name: /^n: any kind, node/ }).first();
    const showDocuments = async () => {
      if (await documents.isVisible()) return;
      await page.getByRole("menuitem", { name: "File", exact: true }).click();
      await page.getByRole("menuitem", { name: "Documents in this browser…", exact: true }).click();
      await expect(documents).toBeVisible({ timeout: 120_000 });
    };
    const history = async (verb: "Undo" | "Redo") => {
      await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
      await page.getByRole("menuitem", { name: verb, exact: true }).click();
    };
    await page.getByRole("button", { name: "Apply to graph", exact: true }).click();
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(saved).toBeVisible({ timeout: 120_000 });
    await showDocuments();
    const rows = documents.locator("li[data-semio-document-id]");
    await expect(rows).toHaveCount(1);
    const firstId = await rows.first().getAttribute("data-semio-document-id");
    expect(firstId).toBeTruthy();
    await documents.getByRole("button", { name: "New document", exact: true }).click();
    await expect(documents).toHaveCount(0, { timeout: 120_000 });
    await expect(page.getByRole("button", { name: "Add rule node", exact: true }).first()).toBeVisible({ timeout: 120_000 });
    await expect(added).toHaveCount(0);
    await page.getByRole("button", { name: "Add rule node", exact: true }).first().click();
    await expect(added).toBeVisible({ timeout: 120_000 });
    await expect(saved).toBeVisible({ timeout: 120_000 });
    await showDocuments();
    await expect(rows).toHaveCount(2, { timeout: 120_000 });
    const ids = await rows.evaluateAll(elements => elements.map(element => element.getAttribute("data-semio-document-id")));
    expect(ids.every(Boolean)).toBe(true);
    expect(new Set(ids).size).toBe(2);
    const secondId = ids.find(id => id !== firstId)!;
    const first = documents.locator("li[data-semio-document-id=\"" + firstId + "\"]");
    const second = documents.locator("li[data-semio-document-id=\"" + secondId + "\"]");
    await first.locator('[data-semio-action="open"]').click();
    await expect(documents).toHaveCount(0, { timeout: 120_000 });
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(added).toHaveCount(0);
    await history("Undo");
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await history("Redo");
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(saved).toBeVisible({ timeout: 120_000 });
    await showDocuments();
    await second.locator('[data-semio-action="open"]').click();
    await expect(documents).toHaveCount(0, { timeout: 120_000 });
    await expect(added).toBeVisible({ timeout: 120_000 });
    await history("Undo");
    await expect(added).toHaveCount(0, { timeout: 120_000 });
    await history("Redo");
    await expect(added).toBeVisible({ timeout: 120_000 });
    await expect(saved).toBeVisible({ timeout: 120_000 });
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(added).toBeVisible({ timeout: 120_000 });
    await expect(saved).toBeVisible({ timeout: 120_000 });
    await showDocuments();
    await expect(rows).toHaveCount(2);
    await first.locator('[data-semio-action="open"]').click();
    await expect(documents).toHaveCount(0, { timeout: 120_000 });
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(added).toHaveCount(0);
    await history("Undo");
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await history("Redo");
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(saved).toBeVisible({ timeout: 120_000 });
    await showDocuments();
    await second.locator('[data-semio-action="open"]').click();
    await expect(documents).toHaveCount(0, { timeout: 120_000 });
    await expect(added).toBeVisible({ timeout: 120_000 });
    await history("Undo");
    await expect(added).toHaveCount(0, { timeout: 120_000 });
    await history("Redo");
    await expect(added).toBeVisible({ timeout: 120_000 });
    await expect(saved).toBeVisible({ timeout: 120_000 });
    await expect(page.getByRole("alert")).toHaveCount(0);
  } finally {
    await context.close();
    await browser.close();
  }
}, 900_000);

smoke("an open browser document hands editing to another tab and keeps its changes", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US" });
  try {
    const writer = await context.newPage();
    await writer.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(writer.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(writer.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });

    const follower = await context.newPage();
    await follower.goto(address!, { waitUntil: "domcontentloaded" });
    const followerStatus = follower.locator('[data-semio-save-state="browser-follower"]');
    await expect(followerStatus).toBeVisible({ timeout: 120_000 });
    await followerStatus.getByRole("button", { name: "Edit here (take over from the other tab)", exact: true }).click();

    await expect(writer.locator('[data-semio-save-state="browser-follower"]')).toBeVisible({ timeout: 120_000 });
    await expect(follower.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    const apply = follower.getByRole("button", { name: "Apply to graph", exact: true });
    await expect(apply).toBeEnabled({ timeout: 120_000 });
    const beforeApply = await follower.evaluate(durableBrowserDocumentRevision);
    expect(beforeApply).toBeGreaterThan(0);
    await apply.click();
    await expect(follower.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(follower.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });

    await expect.poll(() => follower.evaluate(durableBrowserDocumentRevision), { timeout: 120_000 }).toBeGreaterThan(beforeApply);

    await writer.close();
    await follower.reload({ waitUntil: "domcontentloaded" });
    await expect(follower.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
  } finally {
    await context.close();
    await browser.close();
  }
}, 480_000);

smoke("the preview cannot apply a scrubbed step zero", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US" });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    const apply = page.getByRole("button", { name: "Apply to graph", exact: true });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    const before = page.getByRole("application", { name: "Graph before rewriting", exact: true });
    const after = page.getByRole("application", { name: "Graph after rewriting", exact: true });
    const changed = /^b(?:[: ,].*)?, node, ready, changed\b/;
    const afterChange = after.getByRole("button", { name: changed });
    const propertyChange = page.getByText('Node b · property label = "nakagin-core"', { exact: true });
    await expect(afterChange).toBeVisible();
    await expect(before.getByRole("button", { name: changed })).toHaveCount(0);
    await expect(apply).toBeEnabled();
    const browsePanel = after.locator("[data-canvas-outline]");
    const outline = browsePanel.getByRole("listbox");
    await expect(outline).toHaveAttribute("aria-readonly", "true");
    const selection = after.locator("[data-board-selection-json]");
    const beforeBrowse = await selection.getAttribute("data-board-selection-json");
    await browsePanel.getByRole("button", { name: "Board elements", exact: true }).click();
    await expect(outline.locator('[data-outline-target="b"]')).toBeVisible();
    await outline.press("Enter");
    await expect(outline).toBeFocused();
    expect(await selection.getAttribute("data-board-selection-json")).toBe(beforeBrowse);
    await outline.press("Escape");
    const previous = page.getByRole("button", { name: "Previous step", exact: true });
    const announcement = page.locator('[data-ui-node-key="trinity-rewriting.after.step-announcement"]');
    await expect(announcement).toHaveAttribute("aria-live", "polite");
    await expect(announcement).toHaveText("");
    await previous.focus();
    await previous.press("Enter");
    await expect(announcement).toHaveText("Step 0 of 1");
    await expect(previous).toBeFocused();
    await expect(page.getByText("Step 0 of 1", { exact: true }).last()).toBeVisible();
    await expect(afterChange).toHaveCount(0);
    await expect(propertyChange).toHaveCount(0);
    await expect(after.getByRole("button", { name: /^b(?:[: ,].*)?, node, ready$/ })).toBeVisible();
    await expect(apply).toBeDisabled();
    await page.getByRole("button", { name: "Next step", exact: true }).click();
    await expect(announcement).toHaveText("Step 1 of 1");
    await expect(propertyChange.locator("xpath=ancestor::*[@aria-live and @aria-live!='off']")).toHaveCount(0);
    await expect(afterChange).toBeVisible();
    await expect(propertyChange).toBeVisible();
    await expect(apply).toBeEnabled();
  } finally {
    await context.close();
    await browser.close();
  }
}, 180_000);

smoke("the keyboard moves focus marks between preview matches", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US" });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByText("2 matches", { exact: true })).toBeVisible({ timeout: 120_000 });
    const before = page.getByRole("application", { name: "Graph before rewriting", exact: true });
    const marked = before.getByRole("button", { name: /part of the selected match$/ });
    const markedNodes = async () => Promise.all((await marked.all()).map(node => node.ariaSnapshot()));
    const next = page.getByRole("button", { name: "Next match", exact: true });
    await expect(next).toBeEnabled();
    await next.press("Enter");
    await expect(page.getByText("Match 1 of 2", { exact: true })).toBeVisible();
    await expect(marked).toHaveCount(2);
    const first = await markedNodes();
    await expect(next).toBeEnabled();
    await next.press("Enter");
    await expect(page.getByText("Match 2 of 2", { exact: true })).toBeVisible();
    await expect(marked).toHaveCount(2);
    await expect.poll(markedNodes).not.toEqual(first);
    const previous = page.getByRole("button", { name: "Previous match", exact: true });
    await expect(previous).toBeEnabled();
    await previous.press("Enter");
    await expect(page.getByText("Match 1 of 2", { exact: true })).toBeVisible();
    await expect.poll(markedNodes).toEqual(first);
    const all = page.getByRole("button", { name: "Show all matches", exact: true });
    await expect(all).toBeEnabled();
    await all.press("Enter");
    await expect(page.getByText("2 matches", { exact: true })).toBeVisible();
    await expect(marked).toHaveCount(0);
    await expect(before.getByRole("button", { name: /part of a match$/ })).toHaveCount(3);
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("a failed stylesheet offers recovery and reloads the editor", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US" });
  try {
    const page = await context.newPage();
    let failed = false;
    await page.route("**/*", async (route) => {
      if (!failed && route.request().resourceType() === "stylesheet") {
        failed = true;
        await route.fulfill({ status: 500, contentType: "text/plain", body: "Unavailable" });
      } else await route.continue();
    });
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    const reload = page.getByRole("button", { name: "Reload", exact: true });
    await expect(reload).toBeVisible({ timeout: 120_000 });
    expect(failed).toBe(true);
    await expect(page.getByText("Startup stopped", { exact: true })).toBeVisible();
    await page.unrouteAll();
    await reload.click();
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("the single-editor page explains JavaScript in both languages when disabled", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ javaScriptEnabled: false });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    for (const text of ["Graph rewriting", "Graphumschreibung", "The editors need JavaScript.", "Die Editoren brauchen JavaScript."]) {
      await expect(page.getByText(text, { exact: true }).first()).toBeVisible();
    }
  } finally {
    await context.close();
    await browser.close();
  }
}, 120_000);

smoke("the single-editor page gives supported browser guidance without JSPI", async () => {
  const browser = await launchBrowser();
  try {
    for (const locale of ["en-US", "de-DE"]) {
      const context = await browser.newContext({ locale });
      try {
        await context.addInitScript(() => Object.defineProperty(WebAssembly, "promising", { value: undefined }));
        const page = await context.newPage();
        await page.goto(address!, { waitUntil: "domcontentloaded" });
        const notice = page.getByRole("alert").filter({ hasText: /Firefox 153/ });
        await expect(notice).toBeVisible();
        await expect(notice).toContainText(locale === "en-US" ? "This browser cannot run the editors." : "Dieser Browser kann die Editoren nicht ausführen.");
        await expect(notice).toContainText(/Safari (and|und) iOS 27/);
        await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toHaveCount(0);
      } finally {
        await context.close();
      }
    }
  } finally {
    await browser.close();
  }
}, 120_000);
