/** 🔌️ Opt-in, receipt-bound accessible built-in port diagnostic; never emits an acceptance proof.
 * `repo tools exec --light bun -- <ticket>/builtin-port-diagnostic.ts <candidate> [chrome-channel]` */
import { createHash } from "node:crypto";
import { readFile, realpath } from "node:fs/promises";
import { join, resolve } from "node:path";
import { serveFlowSiteV1 } from "./site/serve";
import { flowBrowserContextOptions } from "./site/browser-context";
import { admitCandidateComponents } from "./candidate-components";
import rows from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗂️catalogue/🧪️tests/🔣️ports.json" with { type: "json" };
import words from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗂️catalogue/🌐️translations/🔣️.json" with { type: "json" };
import scene from "../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🌊️flow/🔣️.json" with { type: "json" };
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
      page.on("response", response => { const url = new URL(response.url()); if (url.origin === server.origin.origin && (response.status() >= 500 || (url.pathname.startsWith(`/r/${encodeURIComponent(checked.release)}/`) && response.status() >= 400))) requests.push(`${response.status()} ${url.pathname}`); });
      await page.goto(server.origin.href, { waitUntil: "domcontentloaded", timeout: 90_000 });
      const graph = page.locator(`[data-surface-id="${scene.surface}"][data-host-snapshot-json]`);
      await expect(graph).toBeVisible({ timeout: 90_000 });
      const snapshot = async () => JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!) as { widgets: { id: string; kind: string }[] };
      expect((await snapshot()).widgets).toHaveLength(0);
      for (const row of rows) {
        const name = (words as Record<string, { name: Record<"en" | "de", string> }>)[row.kind]?.name[language];
        if (!name) throw new Error(`Missing palette word: ${row.kind} ${language}`);
        const before = new Set((await snapshot()).widgets.map(widget => widget.id));
        await graph.focus(); await graph.press("f");
        const search = graph.getByRole("textbox");
        await search.fill(name);
        await expect(graph.getByRole("option").first()).toBeVisible();
        await search.press("ArrowDown");
        await graph.getByRole("option", { name, exact: true }).click();
        await expect.poll(async () => (await snapshot()).widgets.filter(widget => !before.has(widget.id)).length).toBe(1);
        const added = (await snapshot()).widgets.find(widget => !before.has(widget.id))!;
        expect(added.kind).toBe(row.kind);
        const item = graph.locator(`[data-graph-outline-node=${JSON.stringify(added.id)}] > ul > li`).first();
        await expect(item).toHaveCount(1);
        const label = row[language];
        await expect.poll(() => item.ariaSnapshot()).toContain(`${label}:`);
        console.log(JSON.stringify({ diagnostic: "builtin-port", release: checked.release, receiptSha256, language, kind: row.kind, port: row.port, label, node: added.id, result: "passed" }));
      }
      expect(errors).toEqual([]); expect(requests).toEqual([]);
    } finally { await context.close(); }
  }
  if (await receiptHash() !== receiptSha256) throw new Error("Publication receipt changed during the diagnostic");
} finally { await browser?.close(); await server.close(); }
