/** 🧪️ Opt-in malformed SVG candidate diagnostic; it writes no acceptance or promotion proof.
 * `repo tools exec --light bun -- <ticket>/malformed-svg-diagnostic.ts <candidate> [chrome-channel]` */
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import type { Download } from "playwright";
import { Flow, texts, watchPageErrors, watchSiteRequests } from "./flow-acceptance";
import { flowBrowserContextOptions } from "./site/browser-context";
import { serveFlowSiteV1 } from "./site/serve";
import { admitCandidateComponents } from "./candidate-components";
import law from "./site/svg-root-law.json" with { type: "json" };
import outputs from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🚪️outputs/🔣️.json" with { type: "json" };
import newDocument from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🆕️new-document/🧫️fixtures/🔣️.json" with { type: "json" };
import { SITE_MANIFEST, readSitePromotionCandidateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

const folder = process.argv[2];
if (!folder) throw new Error("Give the published candidate folder");
const sample = law.cases.find(row => row.name === "truncated root");
if (!sample || sample.text !== "<svg" || sample.wellFormedXml || sample.svgRoot) throw new Error("Expected the neutral truncated SVG case");
const svgFormat = outputs.formats.find(row => row.id === "svg");
if (!svgFormat) throw new Error("Missing authored SVG output format");
const repository = resolve(import.meta.dir, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(repository, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = await import(join(repository, "node_modules/playwright/index.mjs"));
const { expect: baseExpect } = await import(join(repository, "node_modules/@playwright/test/index.mjs"));
const expect = baseExpect.configure({ timeout: 30_000 });
const candidate = await realpath(folder), manifest = join(candidate, SITE_MANIFEST);
const receiptHash = async () => createHash("sha256").update(await readFile(manifest)).digest("hex");
const receiptSha256 = await receiptHash(), checked = await readSitePromotionCandidateV1(candidate, receiptSha256);
const files = new Map(checked.files.map(({ path, sha256 }) => [path, sha256]));
const output = join(import.meta.dir, "🗑️generated", "acceptance"); await mkdir(output, { recursive: true });
const reportRoot = await mkdtemp(join(output, `malformed-svg-${checked.release}-`));
const server = await serveFlowSiteV1(candidate, 0, files), cases: Record<string, unknown>[] = [];
let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
try {
  const descriptors = await admitCandidateComponents(server.origin, checked.release, files);
  browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--enable-gpu", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])], ...(process.argv[3] ? { channel: process.argv[3] } : {}) });
  for (const language of ["en", "de"] as const) {
    const context = await browser.newContext(flowBrowserContextOptions(language));
    const page = await context.newPage(), errors = watchPageErrors(page), requests = watchSiteRequests(page, server.origin, checked.release);
    const entry: Record<string, unknown> = { language, errors, requests, status: "failed" };
    try {
      const flow = new Flow(page, texts(language));
      await flow.open(server.origin, false);
      await flow.command(newDocument.label[language], newDocument.commandId);
      await expect.poll(async () => (await flow.snapshot()).widgets.length).toBe(0);
      const note = await flow.insert(language === "de" ? "Notiz" : "Note");
      expect((await flow.snapshot()).widgets.find(widget => widget.id === note)?.kind).toBe("inputNote");
      await flow.focus(note); await flow.graph.press("Enter");
      const edit = flow.graph.getByRole("textbox", { name: flow.text.ui("noteText"), exact: true });
      await edit.fill(sample.text); await edit.press("Enter");
      await expect.poll(async () => ((await flow.snapshot()).widgets as {id:string;text?:string}[]).find(widget => widget.id === note)?.text).toBe(sample.text);
      const outputNode = await flow.insertExport("svg");
      await flow.connect(note, "text", outputNode, "@");
      await expect.poll(async () => {
        const text = await flow.node(note).textContent() ?? "", at = text.indexOf(flow.text.ui("result"));
        return at >= 0 && text.slice(at).includes(sample.text);
      }, { message: "the note produced the literal as an evaluated output" }).toBe(true);
      const downloads: Download[] = [];
      page.on("download", file => downloads.push(file));
      const refusalNotice = page.getByText(svgFormat.needs[language], { exact: true });
      await expect(refusalNotice).toBeHidden();
      const downloaded = page.waitForEvent("download", { timeout: 30_000 }).then(file => ({ kind: "download" as const, file }), () => null);
      const refused = refusalNotice.waitFor({ state: "visible", timeout: 30_000 }).then(() => ({ kind: "refused" as const }), () => null);
      await flow.panel(outputNode, language === "de" ? "Exportieren" : "Export");
      const result = await Promise.race([downloaded, refused]);
      if (result?.kind === "download") {
        expect(await result.file.failure()).toBeNull();
        const bytes = await readFile(await result.file.path());
        entry.download = { filename: result.file.suggestedFilename(), bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex"), matchesLiteral: bytes.equals(Buffer.from(sample.text)) };
        entry.outcome = bytes.equals(Buffer.from(sample.text)) ? "downloaded-malformed-literal" : "downloaded-other-bytes";
      } else if (result?.kind === "refused") {
        await page.waitForTimeout(1_000);
        entry.outcome = downloads.length ? "refused-and-downloaded" : "explicit-unfit-refusal";
        if (!downloads.length && !errors.length && !requests.length) entry.status = "passed";
      } else entry.outcome = "inconclusive-no-download-or-explicit-refusal";
    } catch (error) { entry.outcome = "inconclusive-interaction"; entry.error = String(error instanceof Error ? error.message : error).slice(0, 2000); }
    entry.screenshot = `${language}-malformed-svg.png`;
    entry.screenshotCaptured = await page.screenshot({ path: join(reportRoot, String(entry.screenshot)) }).then(() => true, () => false);
    await context.close(); cases.push(entry);
  }
  const unchanged = await receiptHash() === receiptSha256;
  const passed = unchanged && cases.length === 2 && cases.every(row => row.status === "passed");
  const report = { kind: "malformed-svg-diagnostic", candidate, release: checked.release, receiptSha256, receiptUnchanged: unchanged, descriptors, browserChannel: process.argv[3] ?? "bundled-chromium", literal: sample.text, cases, passed, limitation: "Diagnostic only; no download after a short observation is not a general proof of absence. No promotion authority." };
  const reportPath = join(reportRoot, "malformed-svg.json"); await writeFile(reportPath, JSON.stringify(report, null, 2) + "\n");
  console.log(`Malformed SVG diagnostic ${passed ? "passed" : "failed or inconclusive"}: ${reportPath}`);
  if (!passed) process.exitCode = 1;
} finally { await browser?.close(); await server.close(); }
