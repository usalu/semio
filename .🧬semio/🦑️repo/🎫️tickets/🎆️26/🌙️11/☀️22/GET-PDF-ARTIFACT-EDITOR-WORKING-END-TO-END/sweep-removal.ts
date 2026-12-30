import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, reveal, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";
import { build, folder, oracle, photos } from "./wave3-fixtures.ts";

/** 🫥️ What happens to removed content, in English and German: a deleted picture stays inside the file on a normal Save and the pane says so, "Remove hidden information" really removes its bytes, and a Save after applying a redaction is timed up to five minutes (an earlier run had no download within 90 s).
 * Saved files are read by pymupdf and pypdf.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file> [picture-<en|de> redaction-<en|de>]` from the repo root.
 * @see ./wave3-oracle.py */
type Language = "en" | "de";
await build();
const words = {
  en: { note: "Save keeps removed content inside the file", dialog: "Remove hidden information?", remove: "Remove", redact: "Apply redactions?", apply: "Apply redactions" },
  de: { note: "Speichern behält Entferntes in der Datei", dialog: "Verborgene Informationen entfernen?", remove: "Entfernen", redact: "Schwärzungen anwenden?", apply: "Schwärzungen anwenden" },
};
const verdict = (language: Language, step: string, pass: boolean, evidence: Record<string, unknown>) => verdicts.push({ step: `${language}: ${step}`, pass, evidence });
const locale = (language: Language) => language === "en" ? "en-US" as const : "de-DE" as const;

async function timedSave(pane: Awaited<ReturnType<typeof session>>, name: string) {
  const started = Date.now();
  const file = await pane.save(name, 300_000).then(saved => ({ path: saved.path, size: saved.bytes.byteLength, error: "" }), error => ({ path: "", size: 0, error: String(error).slice(0, 300) }));
  return { ...file, ms: Date.now() - started };
}

async function picture(browser: Browser, language: Language) {
  const pane = await session(browser, locale(language), `picture-${language}`);
  try {
    await pane.open(join(folder, "pictures.pdf"));
    await pane.page.waitForTimeout(4000);
    await (await uiControl(pane.page, "pdf-view-fit-page")).click();
    await pane.page.waitForTimeout(3000);
    await deletePicture(pane);
    await pane.page.waitForTimeout(3000);
    await pane.showTab("pdf.object");
    const noted = await pane.page.getByText(words[language].note).first().waitFor({ state: "visible", timeout: 10_000 }).then(() => true, () => false);
    await pane.shot(`${language}-picture-deleted`);
    const plain = await timedSave(pane, `${language}-deleted.pdf`);
    const kept = plain.path ? oracle("retained", plain.path, photos.quadrants, "unused") : { ok: false, output: plain.error };
    const gone = plain.path ? oracle("retained", plain.path, photos.quadrants, "absent") : kept;
    verdict(language, "after deleting a picture a normal Save matches what the pane says: the bytes stay and it says so, or they are gone", (kept.ok && noted) || gone.ok, { noted, stillInFile: kept.ok, reader: kept.output, saveMs: plain.ms });
    await pane.press("remove-hidden-information");
    const dialog = pane.page.getByRole("dialog", { name: words[language].dialog });
    const asked = await dialog.waitFor({ state: "visible", timeout: 30_000 }).then(() => true, () => false);
    if (asked) await dialog.getByRole("button", { name: words[language].remove, exact: true }).click();
    await pane.page.waitForTimeout(5000);
    let cleaned = await timedSave(pane, `${language}-cleaned.pdf`);
    if (!cleaned.path) cleaned = await timedSave(pane, `${language}-cleaned.pdf`);
    const absent = cleaned.path ? oracle("retained", cleaned.path, photos.quadrants, "absent") : { ok: false, output: cleaned.error };
    const other = cleaned.path ? oracle("retained", cleaned.path, photos.second, "used") : absent;
    verdict(language, "Remove hidden information takes the deleted picture out of the file and leaves the other one", asked && absent.ok && other.ok, { asked, removed: absent.output, other: other.output, saveMs: cleaned.ms, notices: await pane.notices() });
    consoleVerdict(`${language} picture`, pane);
  } finally { await pane.context.close(); }
}

/** 🖼️ Selects the picture of page 1 on the canvas (placed 150..450 by 342..642 points from the top left) and deletes it through the Object pane. */
async function deletePicture(pane: Awaited<ReturnType<typeof session>>) {
  const target = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(node => {
    const element = node as HTMLCanvasElement, rect = element.getBoundingClientRect();
    const data = element.getContext("2d")!.getImageData(0, 0, element.width, element.height).data;
    let x0 = 1e9, y0 = 1e9, x1 = -1;
    for (let y = 0; y < Math.min(element.height, element.height / 2); y++) for (let x = 0; x < element.width / 2; x++) {
      const i = (y * element.width + x) * 4;
      if (data[i]! > 240 && data[i + 1]! < 20 && data[i + 2]! < 20) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x + 1); }
    }
    if (x1 < 0) return null;
    const scale = rect.width / element.width, zoom = (x1 - x0) * scale / 80;
    return { x: rect.left + x0 * scale + (200 - 40) * zoom, y: rect.top + y0 * scale + (392 - 40) * zoom };
  });
  if (!target) throw new Error("the page marker is not on the canvas");
  await pane.page.mouse.click(target.x, target.y);
  await pane.page.waitForTimeout(2000);
  await pane.showTab("pdf.object");
  if (!await reveal(pane.page, "pdf.object", '[id$="/pdf-object-delete"], [data-ui-node-key="pdf-object-delete"]')) throw new Error("the click on the picture selected nothing that can be deleted");
  await (await uiControl(pane.page, "pdf-object-delete")).click();
}

async function redaction(browser: Browser, language: Language) {
  const pane = await session(browser, locale(language), `redaction-${language}`);
  try {
    const original = join(folder, "pages.pdf");
    await pane.open(original);
    await pane.page.waitForTimeout(3000);
    await pane.act("create-annotation", { page: "1", object: "redact", text: "x", x: "60", y: "580", width: "300", height: "40", red: "0", green: "0", blue: "0" });
    await pane.page.waitForTimeout(3000);
    await pane.press("apply-redactions");
    const dialog = pane.page.getByRole("dialog", { name: words[language].redact });
    const asked = await dialog.waitFor({ state: "visible", timeout: 30_000 }).then(() => true, () => false);
    if (asked) await dialog.getByRole("button", { name: words[language].apply, exact: true }).click();
    await pane.page.waitForTimeout(5000);
    const first = await timedSave(pane, `${language}-redacted.pdf`);
    const second = first.path ? undefined : await timedSave(pane, `${language}-redacted-again.pdf`);
    const file = first.path || second?.path;
    const removed = file ? oracle("without", file, "Page body 1") : { ok: false, output: first.error };
    const kept = file ? oracle("text", file, "2", "Page body 2") : removed;
    const custody = file ? Bun.spawnSync([...python, join(import.meta.dir, "redaction-custody-oracle.py"), original, file, "Page body 1"], { stdout: "pipe", stderr: "pipe" }) : undefined;
    verdict(language, "Save after applying a redaction downloads within 90 s and the redacted text is gone", asked && removed.ok && kept.ok && custody?.exitCode === 0 && first.path !== "" && first.ms <= 90_000, { asked, firstSaveMs: first.ms, firstError: first.error, secondSaveMs: second?.ms, secondError: second?.error, removed: removed.output, custody: custody ? (custody.stdout.toString() + custody.stderr.toString()).trim().slice(0, 1000) : "", notices: await pane.notices(), faults: pane.faults.slice(0, 8) });
    console.log(`TIMING redaction-${language} ${JSON.stringify({ firstSaveMs: first.ms, firstError: first.error, secondSaveMs: second?.ms })}`);
    await pane.shot(`${language}-redaction`);
    consoleVerdict(`${language} redaction`, pane);
  } finally { await pane.context.close(); }
}

await runSteps(["picture-en", "redaction-en", "picture-de", "redaction-de"], { "picture-en": browser => picture(browser, "en"), "picture-de": browser => picture(browser, "de"), "redaction-en": browser => redaction(browser, "en"), "redaction-de": browser => redaction(browser, "de") });
