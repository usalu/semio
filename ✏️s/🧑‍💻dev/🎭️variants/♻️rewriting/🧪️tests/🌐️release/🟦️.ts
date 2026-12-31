import { test } from "bun:test";
import { expect } from "@playwright/test";
import { chromium, webkit, type Page } from "playwright";
import { durableBrowserDocumentRevision } from "./💾️checkpoint.ts";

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
      const board = page.locator(`[data-surface-id="trinity.rewriting.${surface}"][data-board-nodes]`);
      if (!(await board.isVisible())) await page.getByRole("tab", { name: tab, exact: true }).click();
      await expect(board).toBeVisible({ timeout: 120_000 });
      await expect(board.locator("canvas")).toBeVisible();
      await expect(board).toHaveAttribute("data-board-edges", /^\d+$/u);
    }
  } finally {
    await context.close();
    await browser.close();
  }
}, 300_000);

smoke("a working graph cycle can be drawn and restored", async () => {
  const browser = await launchBrowser();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  try {
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("button", { name: "Apply to graph", exact: true })).toBeVisible({ timeout: 120_000 });
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Graph…", exact: true }).click()]);
    await chooser.setFiles({ name: "cycle.graphml", mimeType: "application/graphml+xml", buffer: Buffer.from(await Bun.file(new URL("./cycle.graphml", import.meta.url)).arrayBuffer()) });
    const board = page.locator('[data-surface-id="trinity.rewriting.before"][data-board-nodes]');
    if (!(await board.isVisible())) await page.getByRole("tab", { name: "Before", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-nodes", "3", { timeout: 120_000 });
    await expect(board).toHaveAttribute("data-board-edges", "2", { timeout: 120_000 });
    await expect.poll(async () => JSON.parse(await board.getAttribute("data-board-positions-json") ?? "{}"), { timeout: 120_000 }).toMatchObject({ a: [-100, 0], b: [0, 80], c: [100, 0] });
    await expect.poll(async () => {
      const raw = await board.getAttribute("data-board-handle-positions-json");
      const rows = raw ? JSON.parse(raw).rows : undefined;
      return rows?.filter((row: unknown[]) => row[0] === "r1:cout" || row[0] === "r1:ain") ?? [];
    }, { timeout: 120_000 }).toHaveLength(2);
    const points = await board.evaluate((element) => {
      const box = element.getBoundingClientRect();
      const camera = JSON.parse(element.getAttribute("data-board-camera-json")!);
      const rows = JSON.parse(element.getAttribute("data-board-handle-positions-json")!).rows as [string, number, number, string, string, boolean][];
      return ["r1:cout", "r1:ain"].map(id => {
        const row = rows.find(entry => entry[0] === id && entry[5]);
        if (!row) throw new Error(`Open handle ${id} is not visible`);
        return { x: box.left + (row[1] - camera.x) * camera.zoom + box.width / 2, y: box.top + (row[2] - camera.y) * camera.zoom + box.height / 2 };
      });
    });
    await page.mouse.move(points[0]!.x, points[0]!.y);
    await page.mouse.down();
    await page.mouse.move(points[1]!.x, points[1]!.y, { steps: 20 });
    await page.mouse.up();
    await expect(board).toHaveAttribute("data-board-edges", "3", { timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Undo", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-edges", "2", { timeout: 120_000 });
    await page.getByRole("menuitem", { name: "Edit", exact: true }).click();
    await page.getByRole("menuitem", { name: "Redo", exact: true }).click();
    await expect(board).toHaveAttribute("data-board-edges", "3", { timeout: 120_000 });
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(board).toHaveAttribute("data-board-edges", "3", { timeout: 120_000 });
    const { bytes } = await downloadWorkingGraph(page);
    const exchange = JSON.parse(bytes.toString("utf8")) as {
      graph: { edges: { source: { value: string }, target: { value: string }, sourcePort: string, targetPort: string }[] };
    };
    expect(exchange.graph.edges.map(edge => [edge.source.value, edge.sourcePort, edge.target.value, edge.targetPort].join("/")).sort()).toEqual([
      "a/out/b/in",
      "b/out/c/in",
      "c/out/a/in",
    ]);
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
