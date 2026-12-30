import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import fixture from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌐️world3d/✏️drawing-plane/🧪️tests/🔣️.json" with { type: "json" };

const sessionModule = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts", import.meta.url));
const painterModule = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts", import.meta.url));

test("an affine drawing label selects its node only where the canvas has painted ink", async () => {
  const generated = join(import.meta.dir, "..", "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "canvas-text-pick-")), entry = join(root, "browser.ts");
  let server: ReturnType<typeof Bun.serve> | undefined;
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    await writeFile(entry, [
      'import { JsonLayersCanvasSession } from ' + JSON.stringify(sessionModule) + ';',
      'import { drawSceneNode } from ' + JSON.stringify(painterModule) + ';',
      'Object.assign(window, { JsonLayersCanvasSession, drawSceneNode });',
    ].join("\n"));
    const built = await Bun.build({ entrypoints: [entry], target: "browser", define: { "import.meta.vitest": "undefined", "process.env.NODE_ENV": JSON.stringify("production") }, minify: { syntax: true }, external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"] });
    expect(built.success).toBe(true);
    const script = await built.outputs[0]!.text();
    const font = Bun.file(new URL("../../../../../../../../🧰️framework/🔨️modules/🖼️assets/🔤️fonts/⌨️share-tech-mono/🏛️latin/📖️regular/🗜️compressed.woff2", import.meta.url));
    server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
      switch (new URL(request.url).pathname) {
        case "/browser.js": return new Response(script, { headers: { "content-type": "application/javascript" } });
        case "/font.woff2": return new Response(font, { headers: { "content-type": "font/woff2" } });
        default: return new Response('<style>@font-face{font-family:"Share Tech Mono";src:url(/font.woff2)}</style><canvas></canvas><script type="module" src="/browser.js"></script>', { headers: { "content-type": "text/html" } });
      }
    } });
    browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    const page = await browser.newPage();
    await page.goto(server.url.href);
    const picks = await page.evaluate(async (authored) => {
      const probe = window as unknown as {
        JsonLayersCanvasSession: typeof import("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts").JsonLayersCanvasSession;
        drawSceneNode: typeof import("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts").drawSceneNode;
      };
      await document.fonts.load('16px "Share Tech Mono"');
      const size = 240;
      const label = { ...authored.layers[0]!, pickId: authored.interactionId, text: { ...authored.layers[0]!.text, fontFamily: "Share Tech Mono" as const } };
      const sample = async (zoom: number, dpr: number) => {
        const oracle = document.createElement("canvas");
        const pixels = size * dpr;
        oracle.width = pixels;
        oracle.height = pixels;
        const context = oracle.getContext("2d")!;
        context.setTransform(zoom * dpr, 0, 0, zoom * dpr, pixels / 2, pixels / 2);
        probe.drawSceneNode(context, label, new Map(), dpr);
        const alpha = context.getImageData(0, 0, pixels, pixels).data;
        const ink = alpha.findIndex((value, index) => index % 4 === 3 && value >= 128) >> 2;
        if (ink < 0) throw new Error("The authored label produced no visible ink");
        const x = (ink % pixels + 0.5) / dpr, y = (Math.floor(ink / pixels) + 0.5) / dpr;
        const meta = { role: "meta", pickSelect: true, pick: { domainId: "graph", granularity: "node" } };
        const background = {
          id: "background", pickId: "node-behind", fill: { kind: "solid", color: [0, 0, 0, 1] }, segments: [
            { kind: "move", to: [-100, -100] }, { kind: "line", to: [100, -100] }, { kind: "line", to: [100, 100] }, { kind: "line", to: [-100, 100] }, { kind: "close" },
          ],
        };
        let layers: unknown[] = [meta, background, label];
        const selected: unknown[] = [];
        const session = new probe.JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom }, () => {}, undefined, undefined, undefined, undefined, undefined, undefined,
          ({ targets, merge }) => { selected.push({ targets: JSON.parse(targets as string), merge }); },
        );
        await session.attachCanvas(document.querySelector("canvas")!, size, size, dpr);
        const click = (x: number, y: number, modifiers?: { shift: boolean }) => {
          session.pointerDown(x, y, 0, false, modifiers);
          session.pointerUp(x, y, modifiers);
        };
        click(x, y, { shift: true });
        click(30, 30);
        layers = [meta, background, { ...label, clipRect: [-100, -100, 1, 1] }];
        click(x, y);
        layers = [meta, background, label];
        session.pointerDown(x, y, 0, false);
        session.pointerMove(x + 36, y);
        session.pointerUp(x + 36, y);
        session.detachGpu();
        return selected;
      };
      return [await sample(1, 1), await sample(1.5, 2)];
    }, fixture.valid[0]!);
    const expected = [
      { targets: [{ granularity: "node", id: fixture.valid[0]!.interactionId }], merge: "additive" },
      { targets: [{ granularity: "node", id: "node-behind" }], merge: "replace" },
      { targets: [{ granularity: "node", id: "node-behind" }], merge: "replace" },
    ];
    expect(picks).toEqual([expected, expected]);
  } finally {
    await browser?.close();
    server?.stop(true);
    await rm(root, { force: true, recursive: true });
  }
}, 30_000);
