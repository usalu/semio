/** 🔬️ Checks the preview paint observation against a real Chromium 2D context. */
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { captureGeneration2dPreviewPaint } from "./g2d-preview-paint";
import type { CanvasSceneNode } from "./g2d-preview-paint-renderer";

const entrypoint = fileURLToPath(new URL("./g2d-preview-paint-renderer.ts", import.meta.url));
const renderer = await Bun.build({ entrypoints: [entrypoint], target: "browser", format: "esm", define: { "import.meta.vitest": "undefined" } });
assert.ok(renderer.success);
const browser = await launchBrowserV1();
try {
  const context = await browser.newContext();
  await context.addInitScript(captureGeneration2dPreviewPaint);
  const page = await context.newPage();
  const html = '<div data-surface-id="generation2d.play.preview"><canvas></canvas></div><canvas></canvas>';
  await page.goto("data:text/html," + encodeURIComponent(html));
  await page.addScriptTag({ type: "module", content: await renderer.outputs[0]!.text() });
  await page.waitForFunction(() => "drawGeneration2dSceneNode" in globalThis);
  const observations = await page.evaluate(() => {
    const [preview, other] = [...document.querySelectorAll("canvas")].map(canvas => canvas.getContext("2d", { willReadFrequently: true })!);
    const draw = (globalThis as typeof globalThis & {
      drawGeneration2dSceneNode: (canvas: CanvasRenderingContext2D, layer: CanvasSceneNode, images: Map<string, HTMLImageElement>) => void;
    }).drawGeneration2dSceneNode;
    const rectangle = (width: number): CanvasSceneNode => ({
      segments: [{ kind: "move", to: [0, 0] }, { kind: "line", to: [width, 0] }, { kind: "line", to: [width, 10] }, { kind: "line", to: [0, 10] }, { kind: "close" }],
      stroke: { color: [0, 0, 0, 1], width: 1 },
    });
    const images = new Map<string, HTMLImageElement>();
    draw(other!, rectangle(99), images);
    preview!.stroke(new Path2D("M 0 0 L 100 0"));
    preview!.setTransform(2, 0, 0, 2, 10, 20);
    const edges = [30, 31, 30, 31].map(width => {
      preview!.clearRect(-100, -100, 1000, 1000);
      draw(preview!, rectangle(width), images);
      const screenX = 2 * width + 10;
      return [
        preview!.getImageData(screenX, 30, 1, 1).data[3]! > 0,
        preview!.getImageData(screenX + 3, 30, 1, 1).data[3] === 0,
      ];
    });
    const paints = (globalThis as typeof globalThis & { generation2dPreviewPaints: unknown }).generation2dPreviewPaints;
    return { edges, paints };
  });
  assert.deepEqual(observations.edges, [[true, true], [true, true], [true, true], [true, true]]);
  assert.deepEqual(observations.paints, [30, 31, 30, 31].map((width, i) => ({
    sequence: i + 1,
    points: [[0, 0], [width, 0], [width, 10], [0, 10]],
    transform: [2, 0, 0, 2, 10, 20],
  })));
  console.log("Chromium recorded four styled preview rectangles and excluded the grid and unrelated canvas.");
} finally {
  await browser.close();
}
