/** 🕰️ Receipt-bound bilingual diagnostic; no promotion proof is written.
 * `repo tools exec --light bun -- <ticket>/saved-history-diagnostic.ts <candidate> [chrome-channel]` */
import { createHash } from "node:crypto";
import { readFile, realpath } from "node:fs/promises";
import { join, resolve } from "node:path";
import { serveFlowSiteV1 } from "./site/serve";
import { flowBrowserContextOptions } from "./site/browser-context";
import { historyNodeMatchesV1 } from "./site/saved-history-check";
import { admitCandidateComponents } from "./candidate-components";
import fixture from "../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🌊️flow/🔣️.json" with { type: "json" };
import graphLabels from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🫥️empty-hint/🗣️labels/🔣️.json" with { type: "json" };
import { BROWSER_LAST_DOCUMENT_KEY_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts";
import { BROWSER_STORE_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { SITE_MANIFEST, readSitePromotionCandidateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

const folder = process.argv[2];
if (!folder) throw new Error("Give the published candidate folder");
const repository = resolve(import.meta.dir, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(repository, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = await import(join(repository, "node_modules/playwright/index.mjs"));
const { expect: baseExpect } = await import(join(repository, "node_modules/@playwright/test/index.mjs"));
const expect = baseExpect.configure({ timeout: 30_000 });
const candidate = await realpath(folder), manifest = join(candidate, SITE_MANIFEST);
const receiptHash = async () => createHash("sha256").update(await readFile(manifest)).digest("hex");
const receiptSha256 = await receiptHash(), checked = await readSitePromotionCandidateV1(candidate, receiptSha256);
const files = new Map(checked.files.map(({ path, sha256 }) => [path, sha256]));
const server = await serveFlowSiteV1(candidate, 0, files);
let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
try {
  await admitCandidateComponents(server.origin, checked.release, files);
  browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--enable-gpu", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])], ...(process.argv[3] ? { channel: process.argv[3] } : {}) });
  for (const language of ["en", "de"] as const) {
    const context = await browser.newContext(flowBrowserContextOptions(language));
    try {
      const page = await context.newPage(), errors: string[] = [], requests: string[] = [];
      page.on("pageerror", error => errors.push(error.message));
      page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
      page.on("requestfailed", request => { if (new URL(request.url()).origin === server.origin.origin && request.failure()?.errorText !== "net::ERR_ABORTED") requests.push(`${request.failure()?.errorText} ${request.url()}`); });
      page.on("response", response => { if (new URL(response.url()).origin === server.origin.origin && (response.status() >= 500 || (new URL(response.url()).pathname.startsWith(`/r/${encodeURIComponent(checked.release)}/`) && response.status() >= 400))) requests.push(`${response.status()} ${response.url()}`); });
      page.on("dialog", dialog => { if (dialog.type() === "beforeunload") void dialog.accept(); else { errors.push(`Unexpected ${dialog.type()} dialog`); void dialog.dismiss(); } });
      await page.goto(server.origin.href, { waitUntil: "domcontentloaded", timeout: 90_000 });
      const graph = page.locator(`[data-surface-id="${fixture.surface}"][data-host-snapshot-json]`);
      await expect(graph).toBeVisible({ timeout: 90_000 });
      const snapshot = async () => JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!);
      expect((await snapshot()).widgets).toHaveLength(0);
      await graph.focus(); await graph.press("f");
      await graph.getByRole("textbox").fill(language === "de" ? "Schieberegler" : "Slider");
      await graph.getByRole("option").filter({ hasText: /Slider|Schieberegler/ }).first().click();
      await expect.poll(async () => (await snapshot()).widgets.length).toBe(1);
      const id = (await snapshot()).widgets[0].id as string;
      if (!id) throw new Error("Inserted slider has no identity");
      const saved = async () => { const state = page.locator('[data-semio-save-state="saved"]'); await expect(state).toBeVisible(); await page.waitForTimeout(2_000); await expect(state).toBeVisible(); };
      await saved();
      const identity = async () => page.evaluate(([documentKey, actorKey]) => ({ document: localStorage.getItem(documentKey), actor: localStorage.getItem(actorKey) }), [BROWSER_LAST_DOCUMENT_KEY_V1, `${BROWSER_STORE_POLICY_V1.name}:actor`]);
      const original = await identity();
      if (!original.document || !original.actor) throw new Error("Stored document or actor identity unavailable");
      await graph.focus(); await graph.press(fixture.undo);
      await expect.poll(async () => historyNodeMatchesV1(await snapshot(), id, false)).toBe(true);
      await saved();
      const reopen = async (present: boolean) => {
        await page.reload({ waitUntil: "domcontentloaded", timeout: 90_000 });
        await expect(graph).toBeVisible({ timeout: 90_000 });
        expect(await identity()).toEqual(original);
        await expect.poll(async () => historyNodeMatchesV1(await snapshot(), id, present), { timeout: 60_000 }).toBe(true);
      };
      await reopen(false);
      await graph.focus(); await graph.press(fixture.redo);
      await expect.poll(async () => historyNodeMatchesV1(await snapshot(), id, true)).toBe(true);
      await saved(); await reopen(true);
      await graph.focus(); await graph.press(fixture.undo);
      await expect.poll(async () => historyNodeMatchesV1(await snapshot(), id, false)).toBe(true);
      await saved(); await reopen(false);
      expect(errors).toEqual([]); expect(requests).toEqual([]);
      console.log(JSON.stringify({ diagnostic: "saved-history", language, release: checked.release, receiptSha256, document: original.document, node: id, result: "passed" }));
    } finally { await context.close(); }
  }
  if (await receiptHash() !== receiptSha256) throw new Error("Publication receipt changed during the diagnostic");
} finally { await browser?.close(); await server.close(); }
