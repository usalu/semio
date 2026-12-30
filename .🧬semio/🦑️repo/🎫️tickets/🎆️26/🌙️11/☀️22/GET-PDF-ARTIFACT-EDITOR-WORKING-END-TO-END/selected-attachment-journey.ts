import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { panel, rowIndex } from "./sweep-attachments-draft.ts";
import { consoleVerdict, out, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

type FileProof = { id: string; filename: string; bytes: number; sha256: string };
type SourceProof = { readers: string[]; sourceSha256: string; attachments: (FileProof & { keyBytes: number })[] };
type Delivery = { outputPort: string; reason: string; deliveryPages: number; deliveryBytes: string; elapsedMs: number };
const event = "semio.media.export.poll";
const port = "pdf.attachment";
const oracle = join(import.meta.dir, "selected-attachment-journey-oracle.py");
const mode = process.env.PDF_SELECTED_ATTACHMENT_MODE ?? "full";
if (mode !== "small" && mode !== "full") throw Error("Unknown attachment test mode: " + mode);

function verify<T>(...args: string[]): T {
  const result = Bun.spawnSync([...python, oracle, ...args], { stdout: "pipe", stderr: "pipe", timeout: 30_000 });
  if (result.exitCode !== 0) throw Error((result.stdout.toString() + result.stderr.toString()).slice(-1800));
  return JSON.parse(result.stdout.toString().trim());
}

async function run(browser: Browser, language: "en" | "de") {
  const folder = join(out, language + "-selected-attachment");
  const source = verify<SourceProof>("fixture", folder, mode);
  const downloads: (FileProof & { delivery: Delivery })[] = [];
  const evidence: { phase: string; source: SourceProof; downloads: typeof downloads; error?: string; save?: SourceProof } = {
    phase: "open", source, downloads,
  };
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", "selected-attachment-" + language);
  try {
    const opened = await pane.open(join(folder, "source.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw Error(opened.notice);
    const body = await panel(pane, language);
    for (const id of mode === "small" ? ["neighbor", "empty"] : ["neighbor", "empty", "long"]) {
      const expected = source.attachments.find(row => row.id === id);
      if (!expected) throw Error("missing selected attachment fixture " + id);
      evidence.phase = expected.id;
      await body.getByText(expected.filename, { exact: false }).first().waitFor({ state: "visible", timeout: 30_000 });
      const row = await rowIndex(pane, expected.filename);
      const button = await uiControl(pane.page, "pdf-attachment-" + row + "-download");
      if (!await button.isEnabled()) throw Error("selected attachment download is disabled: " + expected.id);
      await pane.page.evaluate(name => performance.clearMeasures(name), event);
      const [download] = await Promise.all([pane.page.waitForEvent("download", { timeout: 90_000 }), button.click()]);
      if (download.suggestedFilename() !== expected.filename) throw Error("selected attachment filename mismatch");
      const target = join(folder, expected.id + ".bin");
      await download.saveAs(target);
      const actual = verify<FileProof>("download", expected.id, target);
      if (actual.bytes !== expected.bytes || actual.sha256 !== expected.sha256) throw Error("selected attachment bytes mismatch");
      const receipt = await pane.page.waitForFunction(({ name, outputPort, bytes }) => {
        const measures = performance.getEntriesByName(name) as PerformanceMeasure[];
        return measures.map(item => item.detail).find(detail =>
          detail?.reason === "delivery-complete" && detail.outputPort === outputPort && detail.deliveryBytes === bytes
        );
      }, { name: event, outputPort: port, bytes: String(expected.bytes) }, { timeout: 15_000 });
      const delivery = await receipt.jsonValue() as Delivery;
      await receipt.dispose();
      if (delivery.deliveryPages < Math.max(1, Math.ceil(expected.bytes / 4096))) throw Error("selected attachment page proof is incomplete");
      downloads.push({ ...actual, delivery });
    }
    evidence.phase = "save";
    const saved = await pane.save(language + "-selected-original.pdf", 180_000);
    evidence.save = verify<SourceProof>("inspect", saved.path, mode);
    if (JSON.stringify(evidence.save.attachments) !== JSON.stringify(source.attachments)) throw Error("attachment export changed the saved PDF contents");
    evidence.phase = "complete";
  } catch (error) {
    evidence.error = String(error).slice(0, 1300);
  } finally {
    verdicts.push({ step: language + (mode === "small" ? ": selected attachment small and empty files" : ": selected attachment long identity, empty and neighboring files"), pass: evidence.phase === "complete", evidence });
    try { consoleVerdict(language + " selected attachment", pane); } finally { await pane.context.close(); }
  }
}

await runSteps(["en", "de"], { en: browser => run(browser, "en"), de: browser => run(browser, "de") });
