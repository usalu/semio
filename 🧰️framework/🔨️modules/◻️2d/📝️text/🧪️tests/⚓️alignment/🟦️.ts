/** ⚓️ Adapter of the text alignment case: the scene painter is the subject, the native 2D canvas of Chromium driven through Playwright is the oracle; both project a digest of the pixels they paint.
 * @see ./🥒️.feature
 * @see https://playwright.dev/docs/api/class-browsertype#browser-type-launch */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { build } from "esbuild";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

type Vector = { text: string; family?: string; anchor: string; baseline: string; x: number; y: number };

const VECTORS = "shared://⚓️alignment/🔣️.json";
const WIDTH = 180;
const HEIGHT = 100;
const FONTS = resolve(import.meta.dirname, "../../../../🖼️assets/🔤️fonts");
const FOLDERS: Readonly<Record<string, string>> = { Anta: "🚀️anta", "Kelly Slab": "🧱️kelly-slab", "Share Tech Mono": "⌨️share-tech-mono" };

const vectorOf = (ctx: AdapterContext, index: number): Vector => (JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as { cases: Vector[] }).cases[index]!;

async function painted(vector: Vector, role: "subject" | "oracle"): Promise<{ digest: string; inked: number }> {
  const { chromium } = await import("playwright");
  const bundle = role === "subject" ? await build({ entryPoints: [resolve(import.meta.dirname, "../../../🟦️.ts")], bundle: true, write: false, format: "iife", globalName: "drawing", platform: "browser", define: { "import.meta.vitest": "false" } }) : null;
  const font = vector.family === undefined ? null : (await readFile(resolve(FONTS, FOLDERS[vector.family]!, "🏛️latin/📖️regular/🔤️outline.ttf"))).toString("base64");
  const browser = await chromium.launch({ headless: true, channel: "chromium" });
  try {
    const page = await browser.newPage();
    if (bundle !== null) await page.addScriptTag({ content: bundle.outputFiles[0]!.text });
    return await page.evaluate(
      async ({ entry, mode, width, height, font }) => {
        if (font !== null) document.fonts.add(await new FontFace(entry.family!, Uint8Array.from(atob(font), (byte) => byte.charCodeAt(0))).load());
        const canvas = document.createElement("canvas");
        canvas.width = width;
        canvas.height = height;
        const context = canvas.getContext("2d")!;
        if (mode === "subject") {
          const draw = (globalThis as unknown as { drawing: { paintDrawingScene: (context: CanvasRenderingContext2D, scene: unknown) => void } }).drawing;
          draw.paintDrawingScene(context, { width, height, nodes: [{ transform: [1, 0, 0, 1, 4, 3], node: { kind: "text", x: entry.x, y: entry.y, content: entry.text, size: 16, anchor: entry.anchor, baseline: entry.baseline, ...(entry.family === undefined ? {} : { family: entry.family }) }, fill: { kind: "solid", color: [0.2, 0.4, 0.6, 1] } }] });
        } else {
          context.translate(4, 3);
          context.font = `16px ${entry.family === undefined ? "sans-serif" : `"${entry.family}"`}`;
          context.textAlign = entry.anchor === "middle" ? "center" : entry.anchor === "end" ? "right" : "left";
          context.textBaseline = entry.baseline as CanvasTextBaseline;
          context.fillStyle = "rgba(51,102,153,1)";
          entry.text.split("\n").forEach((line, index) => context.fillText(line, entry.x, entry.y + index * 16 * 1.2));
        }
        const data = context.getImageData(0, 0, width, height).data;
        let high = 0xdeadbeef;
        let low = 0x41c6ce57;
        let inked = 0;
        for (let index = 0; index < data.length; index += 1) {
          high = Math.imul(high ^ data[index]!, 2654435761);
          low = Math.imul(low ^ data[index]!, 1597334677);
          if (index % 4 === 3 && data[index]! > 0) inked += 1;
        }
        high = Math.imul(high ^ (high >>> 16), 2246822507) ^ Math.imul(low ^ (low >>> 13), 3266489909);
        low = Math.imul(low ^ (low >>> 16), 2246822507) ^ Math.imul(high ^ (high >>> 13), 3266489909);
        return { digest: `${(high >>> 0).toString(16).padStart(8, "0")}${(low >>> 0).toString(16).padStart(8, "0")}`, inked };
      },
      { entry: vector, mode: role, width: WIDTH, height: HEIGHT, font },
    );
  } finally {
    await browser.close();
  }
}

const rows: Readonly<Record<string, number>> = { "placement-start-alphabetic": 0, "placement-middle-middle": 1, "placement-end-top": 2, "placement-middle-bottom": 3, "authored-fonts-anta": 4, "authored-fonts-kelly-slab": 5, "authored-fonts-anta-lines": 6, "authored-fonts-share-tech-mono": 7 };

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: Object.fromEntries(
    Object.entries(rows).map(([id, index]) => [
      id,
      {
        subject: async (ctx: AdapterContext) => ({ projection: await painted(vectorOf(ctx, index), "subject") }),
        oracle: async (ctx: AdapterContext) => ({ projection: await painted(vectorOf(ctx, index), "oracle") }),
      },
    ]),
  ),
});
