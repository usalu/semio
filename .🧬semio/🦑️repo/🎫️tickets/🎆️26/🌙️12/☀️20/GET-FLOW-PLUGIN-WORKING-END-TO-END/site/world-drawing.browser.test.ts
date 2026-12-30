import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import fixture from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌐️world3d/✏️drawing-plane/🧪️tests/🔣️.json" with { type: "json" };

const inkModule = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🖋️ink/🟦️.ts", import.meta.url));
const boundaryModule = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧯️fault-boundary/🟦️.tsx", import.meta.url));
const labelsModule = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx", import.meta.url));
const visualModule = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/✏️drawing-planes/🟦️.tsx", import.meta.url));

test("the browser draws, depth-tests and picks the authored text plane", async () => {
  const generated = join(import.meta.dir, "..", "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "world-text-")), entry = join(root, "browser.ts");
  let server: ReturnType<typeof Bun.serve> | undefined;
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    await writeFile(entry, [
      'import { makeWorldDrawingPlaneVisualV1, WorldDrawingPlanesV1 } from ' + JSON.stringify(visualModule) + ';',
      'import { readCanvasInkPalette } from ' + JSON.stringify(inkModule) + ';',
      'import { ShellFaultBoundary } from ' + JSON.stringify(boundaryModule) + ';',
      'import { shellLabel } from ' + JSON.stringify(labelsModule) + ';',
      'import { uiI18n } from "@semio-tech/ui-react";',
      'import { createElement } from "react";',
      'import { createRoot } from "react-dom/client";',
      'import { Canvas } from "@react-three/fiber";',
      'import * as THREE from "three";',
      'Object.assign(window, { makeWorldDrawingPlaneVisualV1, WorldDrawingPlanesV1, createElement, createRoot, Canvas, THREE, readCanvasInkPalette, ShellFaultBoundary, shellLabel, uiI18n });',
    ].join("\n"));
    const built = await Bun.build({ entrypoints: [entry], target: "browser", external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"], define: { "process.env.NODE_ENV": JSON.stringify("production"), "import.meta.vitest": "undefined" } });
    expect(built.success).toBe(true);
    const script = await built.outputs[0]!.text();
    const font = Bun.file(new URL("../../../../../../../../🧰️framework/🔨️modules/🖼️assets/🔤️fonts/⌨️share-tech-mono/🏛️latin/📖️regular/🗜️compressed.woff2", import.meta.url));
    server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
      switch (new URL(request.url).pathname) {
        case "/browser.js": return new Response(script, { headers: { "content-type": "application/javascript" } });
        case "/font.woff2": return new Response(font, { headers: { "content-type": "font/woff2" } });
        default: return new Response('<style>body{margin:0}@font-face{font-family:"Share Tech Mono";src:url(/font.woff2)}</style><div id="mount" style="width:320px;height:320px"></div><script type="module" src="/browser.js"></script>', { headers: { "content-type": "text/html" } });
      }
    } });
    browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
    const page = await browser.newPage({ viewport: { width: 400, height: 400 } });
    const failures: string[] = [];
    page.on("pageerror", error => failures.push(error.message));
    page.on("console", event => { if (event.type() === "error") failures.push(event.text()); });
    await page.goto(server.url.href);
    const result = await page.evaluate(async (authored) => {
      const probe = window as unknown as {
        makeWorldDrawingPlaneVisualV1: typeof import("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/✏️drawing-planes/🟦️.tsx").makeWorldDrawingPlaneVisualV1;
        WorldDrawingPlanesV1: typeof import("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/✏️drawing-planes/🟦️.tsx").WorldDrawingPlanesV1;
        createElement: typeof import("react").createElement; createRoot: typeof import("react-dom/client").createRoot;
        Canvas: typeof import("@react-three/fiber").Canvas; THREE: typeof import("three"); selections: string[];
        mountState?: import("@react-three/fiber").RootState;
        showForeground?: () => void;
        showFallback?: () => void;
        showThemeInk?: () => void;
        themeInkMatches?: () => boolean;
        readCanvasInkPalette: () => { foreground: readonly number[] };
        fontFailures?: number;
      };
      await document.fonts.load('16px "Share Tech Mono"');
      const plane = { ...authored, axisY: [0, -1, 0], layers: authored.layers.map(layer => ({ ...layer, text: { ...layer.text, fontFamily: "Share Tech Mono" } })) };
      const visual = probe.makeWorldDrawingPlaneVisualV1(plane as unknown as Parameters<typeof probe.makeWorldDrawingPlaneVisualV1>[0])!;
      if (!visual) throw new Error("The authored drawing made no texture");
      const { THREE } = probe, n = 320;
      const [[left, bottom], [right, top]] = visual.bounds;
      const centerX = (left! + right!) / 2, centerY = (top! + bottom!) / 2;
      const span = Math.max(right! - left!, top! - bottom!) + 8;
      const scale = n / span;
      const camera = new THREE.OrthographicCamera(-span / 2, span / 2, span / 2, -span / 2, 0.1, 1000);
      camera.position.set(centerX, centerY, 500);
      const renderer = new THREE.WebGLRenderer({ antialias: false });
      renderer.setSize(n, n, false);
      const target = new THREE.WebGLRenderTarget(n, n);
      const scene = new THREE.Scene();
      scene.background = new THREE.Color(0x151839);
      const mesh = new THREE.Mesh(visual.geometry, visual.material);
      scene.add(mesh);
      const rgba = (visual.texture.image as HTMLCanvasElement).getContext("2d")!.getImageData(0, 0, visual.width, visual.height).data;
      const alpha = (x: number, y: number) => rgba[(y * visual.width + x) * 4 + 3] ?? 0;
      let ink: [number, number] | undefined;
      let gap: [number, number] | undefined;
      for (let y = 2; y + 2 < visual.height; y++) for (let x = 2; x + 2 < visual.width; x++) {
        if (!ink && alpha(x, y) > 160 && alpha(x, visual.height - 1 - y) < 8) ink = [x, y];
        if (!gap && alpha(x, y) === 0 && alpha(x - 1, y) === 0 && alpha(x + 1, y) === 0 && alpha(x, y - 1) === 0 && alpha(x, y + 1) === 0) gap = [x, y];
      }
      if (!ink || !gap) throw new Error("The glyph texture lacks a usable ink or transparent sample");
      const pick = ([x, y]: [number, number]) => visual.hit((x + 0.5) / visual.width, 1 - (y + 0.5) / visual.height);
      if (!pick(ink) || pick(gap)) throw new Error("Picking differs from the native canvas texture");
      const position = ([x, y]: [number, number]): [number, number] => [
        left! + (x + 0.5) / visual.width * (right! - left!),
        top! - (y + 0.5) / visual.height * (top! - bottom!),
      ];
      const coords = ([wx, wy]: [number, number]): [number, number] => [n / 2 + (wx - centerX) * scale, n / 2 - (wy - centerY) * scale];
      const glyph = coords(position(ink)), empty = coords(position(gap));
      const pixel = ([x, y]: [number, number]) => {
        renderer.setRenderTarget(target);
        renderer.render(scene, camera);
        const rgba = new Uint8Array(4);
        renderer.readRenderTargetPixels(target, Math.floor(x), n - 1 - Math.floor(y), 1, 1, rgba);
        return [...rgba];
      };
      const inkPixel = pixel(glyph);
      const blankPixel = pixel(empty);
      const cover = new THREE.Mesh(new THREE.PlaneGeometry(span, span), new THREE.MeshBasicMaterial({ color: 0x43f022 }));
      cover.position.set(centerX, centerY, 1);
      scene.add(cover);
      const frontPixel = pixel(glyph);
      mesh.visible = false;
      const referenceCover = pixel(glyph);
      scene.remove(cover);
      const referenceBlank = pixel(empty);
      cover.geometry.dispose(); cover.material.dispose(); renderer.dispose(); target.dispose();
      visual.geometry.dispose(); visual.material.dispose(); visual.texture.dispose();

      const farLayer = { ...plane.layers[0]!, transform: [1, -0.5, 2, 1.5, 9000, -9] };
      const sparse = probe.makeWorldDrawingPlaneVisualV1({ ...plane, layers: [...plane.layers, farLayer] } as unknown as Parameters<typeof probe.makeWorldDrawingPlaneVisualV1>[0])!;
      const farExtent = { maxX: sparse.bounds[1][0], width: sparse.width };
      sparse.geometry.dispose(); sparse.material.dispose(); sparse.texture.dispose();
      probe.selections = [];
      const mount = probe.createRoot(document.querySelector("#mount")!);
      const canvasProps = {
        orthographic: true, camera: { position: [centerX, centerY, 500] as const, near: 0.1, far: 1000, zoom: scale },
        gl: { antialias: false }, style: { width: n, height: n },
        onCreated: (state: import("@react-three/fiber").RootState) => { probe.mountState = state; },
      };
      const drawing = probe.createElement(probe.WorldDrawingPlanesV1, {
        planesJson: JSON.stringify([plane]), select: (id: string) => probe.selections.push(id),
        report: (_id: string, bounds: unknown) => { if (bounds) document.documentElement.dataset.planeReady = "true"; },
      });
      mount.render(probe.createElement(probe.Canvas, canvasProps, drawing));
      probe.showForeground = () => mount.render(probe.createElement(probe.Canvas, canvasProps, drawing,
        probe.createElement("mesh", {
          name: "foreground", position: [centerX, centerY, 1],
          onPointerDown: (event: import("@react-three/fiber").ThreeEvent<PointerEvent>) => {
            event.stopPropagation();
            probe.selections.push("foreground");
          },
        }, probe.createElement("planeGeometry", { args: [span, span] }), probe.createElement("meshBasicMaterial", { color: 0x43f022 })),
      ));
      const fallback = { ...plane, layers: plane.layers.map(layer => ({ ...layer, text: { ...layer.text, fontFamily: "Kelly Slab" } })) };
      probe.showFallback = () => {
        const loadFont = document.fonts.load.bind(document.fonts);
        document.fonts.load = (font, text) => {
          if (!font.includes("Kelly Slab")) return loadFont(font, text);
          probe.fontFailures = (probe.fontFailures ?? 0) + 1;
          return Promise.reject(new Error("Fixture font unavailable"));
        };
        mount.render(probe.createElement(probe.Canvas, canvasProps,
        probe.createElement(probe.WorldDrawingPlanesV1, {
          planesJson: JSON.stringify([fallback]), select: () => {},
          report: (_id: string, bounds: unknown) => { if (bounds) document.documentElement.dataset.fallbackReady = "true"; },
        }),
        ));
      };
      const inkPlane = { ...plane, layers: [{ ...plane.layers[0]!, opacity: 1, stroke: undefined, text: { content: "THEME", fontFamily: "Share Tech Mono", size: 24 }, fill: { kind: "solid", ink: { role: "foreground" } } }] };
      probe.showThemeInk = () => mount.render(probe.createElement(probe.Canvas, canvasProps,
        probe.createElement(probe.WorldDrawingPlanesV1, {
          planesJson: JSON.stringify([inkPlane]), select: () => {}, report: () => {},
        }),
      ));
      probe.themeInkMatches = () => {
        const mesh = probe.mountState?.scene.children.find(child => child instanceof THREE.Mesh) as import("three").Mesh<import("three").BufferGeometry, import("three").MeshBasicMaterial> | undefined;
        const canvas = mesh?.material.map?.image as HTMLCanvasElement | undefined;
        const rgba = canvas?.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height).data;
        if (!rgba) return false;
        const expected = probe.readCanvasInkPalette().foreground;
        const index = rgba.findIndex((value, i) => i % 4 === 3 && value === 255) - 3;
        return index >= 0 && expected.slice(0, 3).every((value, i) => Math.abs(rgba[index + i]! - value) <= 1);
      };
      return { inkPixel, blankPixel, frontPixel, referenceCover, referenceBlank, farExtent, glyphWorld: position(ink), emptyWorld: position(gap) };
    }, fixture.valid[0]!);

    expect(result.inkPixel).not.toEqual(result.referenceBlank);
    expect(result.blankPixel).toEqual(result.referenceBlank);
    expect(result.frontPixel).toEqual(result.referenceCover);
    expect(result.frontPixel).not.toEqual(result.inkPixel);
    expect(result.farExtent.width).toBeLessThanOrEqual(4096);
    expect(result.farExtent.maxX).toBeGreaterThan(9000);
    await page.waitForFunction(() => document.documentElement.dataset.planeReady === "true");
    const points = await page.evaluate(async ({ glyphWorld, emptyWorld }) => {
      await new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
      const { mountState, THREE } = window as unknown as { mountState: import("@react-three/fiber").RootState; THREE: typeof import("three") };
      if (!mountState.scene.children.some(child => child.type === "Mesh")) throw new Error("The authored plane did not mount in the scene");
      const rect = mountState.gl.domElement.getBoundingClientRect();
      return [emptyWorld, glyphWorld].map(([x, y]) => {
        const point = new THREE.Vector3(x, y, 0).project(mountState.camera);
        return [rect.left + (point.x + 1) * rect.width / 2, rect.top + (1 - point.y) * rect.height / 2] as const;
      });
    }, result);
    await page.mouse.click(...points[0]!);
    await page.mouse.click(...points[1]!);
    expect(await page.evaluate(() => (window as unknown as { selections: string[] }).selections)).toEqual([fixture.valid[0]!.interactionId]);
    await page.evaluate(() => (window as unknown as { showForeground(): void }).showForeground());
    await page.waitForFunction(() => {
      const { mountState } = window as unknown as { mountState: import("@react-three/fiber").RootState };
      return mountState.scene.getObjectByName("foreground")?.matrixWorld.elements[14] === 1;
    });
    await page.mouse.click(...points[1]!);
    expect(await page.evaluate(() => (window as unknown as { selections: string[] }).selections)).toEqual([fixture.valid[0]!.interactionId, "foreground"]);
    await page.evaluate(() => (window as unknown as { showFallback(): void }).showFallback());
    try {
      await page.waitForFunction(() => document.documentElement.dataset.fallbackReady === "true", undefined, { timeout: 5000 });
    } catch (error) {
      const probe = await page.evaluate(() => {
        const { fontFailures, mountState } = window as unknown as { fontFailures?: number; mountState: import("@react-three/fiber").RootState };
        return { fontFailures, meshes: mountState.scene.children.map(child => child.name || child.type) };
      });
      throw new Error(JSON.stringify({ probe, failures }), { cause: error });
    }
    expect(await page.evaluate(() => (window as unknown as { fontFailures?: number }).fontFailures)).toBe(1);
    await page.evaluate(() => (window as unknown as { showThemeInk(): void }).showThemeInk());
    const verifyInk = () => page.waitForFunction(() => (window as unknown as { themeInkMatches(): boolean }).themeInkMatches(), undefined, { timeout: 5000 });
    await verifyInk();
    await page.evaluate(() => {
      const probe = window as unknown as {
        mountState: import("@react-three/fiber").RootState;
        priorDisposed: boolean;
        themeFontHeld: boolean;
        releaseThemeFont: () => void;
      };
      const mesh = probe.mountState.scene.children.find(child => child.type === "Mesh") as import("three").Mesh<import("three").BufferGeometry, import("three").MeshBasicMaterial>;
      probe.priorDisposed = false;
      mesh.material.map!.addEventListener("dispose", () => { probe.priorDisposed = true; });
      const loadFont = document.fonts.load.bind(document.fonts);
      document.fonts.load = (font, text) => {
        if (!font.includes("Share Tech Mono")) return loadFont(font, text);
        probe.themeFontHeld = true;
        return new Promise((resolve, reject) => {
          probe.releaseThemeFont = () => { void loadFont(font, text).then(resolve, reject); };
        });
      };
      document.documentElement.classList.add("dark");
    });
    await page.waitForFunction(() => (window as unknown as { themeFontHeld: boolean }).themeFontHeld, undefined, { timeout: 5000 });
    const disposedWhileWaiting = await page.evaluate(() => (window as unknown as { priorDisposed: boolean }).priorDisposed);
    await page.evaluate(() => (window as unknown as { releaseThemeFont(): void }).releaseThemeFont());
    expect(disposedWhileWaiting).toBe(false);
    await verifyInk();
    await page.waitForFunction(() => (window as unknown as { priorDisposed: boolean }).priorDisposed, undefined, { timeout: 5000 });
    const faultPage = await browser.newPage();
    const uncaught: string[] = [];
    faultPage.on("pageerror", error => uncaught.push(error.message));
    await faultPage.goto(server.url.href);
    await faultPage.evaluate(async (authored) => {
      const probe = window as unknown as { createElement: typeof import("react").createElement; createRoot: typeof import("react-dom/client").createRoot; Canvas: typeof import("@react-three/fiber").Canvas; WorldDrawingPlanesV1: typeof import("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/✏️drawing-planes/🟦️.tsx").WorldDrawingPlanesV1; ShellFaultBoundary: typeof import("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧯️fault-boundary/🟦️.tsx").ShellFaultBoundary; shellLabel: (key: string) => string; uiI18n: { changeLanguage(language: string): Promise<unknown> }; fireImage?: () => void };
      Object.assign(window, { unhandledDrawingRejections: [] });
      window.addEventListener("unhandledrejection", event => (window as unknown as { unhandledDrawingRejections: string[] }).unhandledDrawingRejections.push(String(event.reason)));
      await probe.uiI18n.changeLanguage("de");
      document.documentElement.lang = "de";
      class DelayedImage extends EventTarget {
        src = "";
        complete = false;
        constructor() { super(); probe.fireImage = () => this.dispatchEvent(new Event("load")); }
      }
      Object.assign(window, { Image: DelayedImage });
      const plane = { ...authored, bounds: [0, 0, 40, 40], layers: [...authored.layers, { image: { src: "fixture-image" } }] };
      const other = probe.createElement("mesh", { name: "other", position: [40, -40, 2], onPointerDown: () => { document.documentElement.dataset.otherPicked = "true"; } }, probe.createElement("boxGeometry", { args: [20, 20, 1] }), probe.createElement("meshBasicMaterial", { color: "red" }));
      const root = probe.createRoot(document.querySelector("#mount")!);
      const renderPlane = (authoredPlane: typeof plane) => {
        const drawing = probe.createElement(probe.WorldDrawingPlanesV1, { planesJson: JSON.stringify([authoredPlane]), select: () => {}, report: (_id: string, bounds: unknown) => { if (bounds) document.documentElement.dataset.faultPlaneReady = "true"; } });
        const canvas = probe.createElement(probe.Canvas, { camera: { position: [0, 0, 100] }, style: { width: 320, height: 320 } }, drawing, other);
        root.render(probe.createElement(probe.ShellFaultBoundary, { boundaryId: "fixture-world", fallbackLabel: probe.shellLabel("ui.common.renderError") as never, onFault: (_fault: unknown, error: Error) => { document.documentElement.dataset.caught = error.message; } }, canvas));
      };
      Object.assign(window, { replaceFaultPlane: () => renderPlane({ ...plane, layers: authored.layers }) });
      renderPlane(plane);
    }, fixture.valid[0]!);
    await faultPage.waitForFunction(() => document.documentElement.dataset.faultPlaneReady === "true");
    const failLateImage = () => faultPage.evaluate(() => {
      const original = CanvasRenderingContext2D.prototype.setTransform;
      CanvasRenderingContext2D.prototype.setTransform = function () { throw new Error("fixture late drawing failure"); };
      try { (window as unknown as { fireImage(): void }).fireImage(); }
      finally { CanvasRenderingContext2D.prototype.setTransform = original; }
    });
    await failLateImage();
    const sceneAlert = faultPage.locator('[role="alert"][data-shell-fault-boundary="world-drawing-label-1"]');
    await sceneAlert.waitFor({ timeout: 5000 });
    expect(await sceneAlert.textContent()).toContain("fixture late drawing failure");
    expect(await sceneAlert.textContent()).toContain("Renderfehler");
    expect(await faultPage.evaluate(() => document.documentElement.dataset.caught)).toBeUndefined();
    expect(uncaught).toEqual([]);
    await faultPage.mouse.click(245, 245);
    expect(await faultPage.evaluate(() => document.documentElement.dataset.otherPicked)).toBe("true");
    await faultPage.evaluate(() => { delete document.documentElement.dataset.faultPlaneReady; });
    await sceneAlert.getByRole("button").click();
    await sceneAlert.waitFor({ state: "detached", timeout: 5000 });
    await faultPage.waitForFunction(() => document.documentElement.dataset.faultPlaneReady === "true");
    await failLateImage();
    await sceneAlert.waitFor({ timeout: 5000 });
    await faultPage.evaluate(() => {
      delete document.documentElement.dataset.faultPlaneReady;
      (window as unknown as { replaceFaultPlane(): void }).replaceFaultPlane();
    });
    await sceneAlert.waitFor({ state: "detached", timeout: 5000 });
    await faultPage.waitForFunction(() => document.documentElement.dataset.faultPlaneReady === "true");
    expect(uncaught).toEqual([]);
    expect(await faultPage.evaluate(() => (window as unknown as { unhandledDrawingRejections: string[] }).unhandledDrawingRejections)).toEqual([]);
    await faultPage.close();
  } finally {
    await browser?.close();
    server?.stop(true);
    await rm(root, { force: true, recursive: true });
  }
}, 30_000);
