import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const url = new URL(process.argv[2] ?? "");
const dimension = process.argv[3] ?? "2d";
if (dimension !== "2d" && dimension !== "3d") throw Error("Pass 2d or 3d");
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1" || !url.port) throw Error("Use a local FEM editor origin");
const matrix = join(resolve(import.meta.dir, "../../../../../../.."), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
const digest = async () => {
  const response = await fetch(receiptUrl);
  const { wasmSha256 } = await response.json();
  if (!response.ok || !/^[0-9a-f]{64}$/.test(wasmSha256)) throw Error("Missing component receipt");
  return wasmSha256;
};
const wasmSha256 = await digest();
if (process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("Unexpected serving component");
const out = join(import.meta.dir, "🗑️generated", "tree-window-keyboard-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
let observed: { path: string; total: number; position: number; after: number } | undefined;

try {
  await ctx.init();
  await ctx.boot(90_000);
  const nodeCountBefore = (await ctx.counts())?.Nodes;
  if (!Number.isSafeInteger(nodeCountBefore)) throw Error("Missing seeded node count");
  ctx.verbKinds ??= new Map();
  ctx.verbKinds.set("addNode", "command");
  const extra = 28;
  for (let index = 0; index < extra; index++) {
    const point = { x: 20 + index * 0.125, y: 1.25 };
    const inserted = await ctx.runAction("addNode", dimension === "3d" ? { ...point, z: 2.5 } : point, { win: "model" });
    if (!inserted.pass) throw Error(inserted.observed);
  }
  if (await ctx.until(async () => (await ctx.counts())?.Nodes === nodeCountBefore + extra, 30_000, 120) < 0) {
    throw Error("Not all keyboard fixture nodes were authored");
  }
  await ctx.page.setViewportSize({ width: 1280, height: 480 });
  await ctx.panel("Artifact", true);
  await ctx.expandGroup("Nodes");
  const branch = ctx.artTree().locator('[data-tree-window-path$=".nodes"][data-tree-window-total]').first();
  await branch.waitFor({ timeout: 20_000 });
  const windowRows = branch.locator(':scope > [role="treeitem"][data-tree-window-row]');
  const boundary = windowRows.last();
  if (await ctx.until(async () => {
    const total = Number(await branch.getAttribute("data-tree-window-total"));
    const position = await windowRows.count() ? Number(await boundary.getAttribute("aria-posinset")) : 0;
    const path = await branch.getAttribute("data-tree-window-path");
    if (!path || position <= 0 || position >= total) return false;
    observed = { path, total, position, after: 0 };
    return true;
  }, 15_000, 120) < 0 || !observed) throw Error("The node list did not expose a trailing virtual range");
  const { position, path } = observed;
  const exact = branch.locator('[aria-posinset="' + position + '"][role="treeitem"]');
  await exact.evaluate((row) => (row as HTMLElement).focus({ preventScroll: true }));
  await ctx.page.keyboard.press("ArrowDown");
  const focused = async () => ctx.page.evaluate((expectedPath: string) => {
    const active = document.activeElement;
    const owner = active?.closest("[data-tree-window-path]");
    return owner?.getAttribute("data-tree-window-path") === expectedPath ? Number(active?.getAttribute("aria-posinset")) : 0;
  }, path);
  if (await ctx.until(async () => await focused() === position + 1, 15000, 120) < 0) {
    throw Error("ArrowDown stopped at the streamed node boundary, observed focus " + await focused());
  }
  observed.after = await focused();
  await ctx.page.keyboard.press("ArrowUp");
  if (await ctx.until(async () => await focused() === position, 15000, 120) < 0) throw Error("ArrowUp did not restore the prior node focus");
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: true, wasmSha256, ...observed }, null, 2));
  console.log("PASS " + dimension + " mounted virtual Nodes focus " + position + " → " + observed.after + " → " + position);
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: false, wasmSha256, observed, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("tree-keyboard-failure").catch(() => undefined);
  throw error;
} finally { await browser.close(); }
