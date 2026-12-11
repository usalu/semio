/** 📕️ PDF export reopened with pikepdf (qpdf's engine), PDFium and reportlab's AFM metrics: the subject writes the PDF and hands over its bytes as `raw`, the oracle reads them with its own readers.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the oracle
 */
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { DrawingScene } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { helveticaWidth, PT_PER_MM, winAnsiBytes, writePdf } from "../../🔨️modules/📤️export/📕️pdf/🟦️.ts";

const scene = (): DrawingScene => JSON.parse(readFileSync(new URL("../../🧫️fixtures/📕️pdf-reopen/🔣️.json", import.meta.url), "utf8")) as DrawingScene;
const second = (): DrawingScene => ({ ...scene(), widthMm: 100, heightMm: 30 });
const base64 = (bytes: Uint8Array): string => Buffer.from(bytes).toString("base64");
const cents = (value: number): number => Math.round(value * 100) / 100;
const SAMPLES: readonly (readonly [string, boolean])[] = [["The quick brown fox 0123456789 (m/s)", false], ["Walking commuter 1:100", true], ["1,80 m · 2,5 m² 20 °C", false], ["W.i-l|l", false]];

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "structure-and-boxes": {
      subject: () => {
        const pages = [scene(), second()];
        return {
          raw: JSON.stringify({ pdf: base64(writePdf(pages)), samples: SAMPLES }),
          projection: {
            problems: [],
            version: "1.7",
            pages: pages.length,
            title: "Walking commuter / Gehender Pendler",
            subjectPrefix: true,
            subjectRepresentation: true,
            rawIdAbsent: true,
            mediaBoxes: pages.map((page) => [0, 0, cents(page.widthMm * PT_PER_MM), cents(page.heightMm * PT_PER_MM)]),
          },
        };
      },
    },
    "raster-size": {
      subject: () => ({
        raw: JSON.stringify({ pdf: base64(writePdf([scene()])) }),
        projection: { widthPx: true, heightPx: true, figureHeightMm: true, figureWidthMm: true, patternColours: true, tint: true },
      }),
    },
    "winansi-text": {
      subject: () => ({
        raw: JSON.stringify({ pdf: base64(writePdf([scene()])) }),
        projection: {
          plain: winAnsiBytes("·²°"),
          transliterated: winAnsiBytes("−5 ≤ ü"),
          text: { label: true, middle: true, end: true },
        },
      }),
    },
    "helvetica-widths": {
      subject: () => ({
        raw: JSON.stringify({ samples: SAMPLES }),
        projection: SAMPLES.map(([text, bold]) => Math.round(helveticaWidth(text, bold) * 1e6) / 1e6),
      }),
    },
    "deterministic-progress-cancel": {
      subject: () => {
        const first = writePdf([scene()]);
        const again = writePdf([scene()]);
        const seen: number[] = [];
        const pages = [scene(), second()];
        const bytes = writePdf(pages, { progress: (done, total) => seen.push(done * 10 + total) });
        const controller = new AbortController();
        controller.abort();
        let cancelled = false;
        try {
          writePdf([scene()], { signal: controller.signal });
        } catch {
          cancelled = true;
        }
        return { raw: JSON.stringify({ first: base64(first), again: base64(again), two: base64(bytes) }), projection: { identical: Buffer.compare(Buffer.from(first), Buffer.from(again)) === 0, progress: seen, cancelled } };
      },
    },
  },
});
