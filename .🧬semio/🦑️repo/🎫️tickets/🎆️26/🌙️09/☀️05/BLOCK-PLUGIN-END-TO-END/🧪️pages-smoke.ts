import assert from "node:assert/strict";
import { chromium } from "playwright";

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const browserChannel = process.argv[3];
const forestExample = "hexagonal-cut-concrete-forest-left";
const forestMesh = "/mesh/🧊️hexagonal-cut-concrete-forest-left.glb";

const editors = [
  { route: "block2d", label: /^Block 2D/, surfaces: ["block2d.play.canvas2d/board"] },
  { route: "block3d", label: /^Block 3D/, surfaces: ["block3d.play.world"], world: "block3d.play.world" },
  { route: "block5d", label: /^Block 5D/, surfaces: ["block5d.play.board", "block5d-play-world"], world: "block5d-play-world" },
];
const environments = [
  { name: "desktop", locale: "en-US", viewport: { width: 1440, height: 900 } },
  { name: "phone", locale: "de-DE", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true },
];

/** 🔍️ Read the projected camera's relative magnification from the public surface DOM. */
function worldMagnification({ selector, min = 0, max = Infinity }: { selector: string; min?: number; max?: number }): number | false {
  const raw = document.querySelector(selector)?.getAttribute("data-viewport-camera-json");
  if (!raw) return false;
  const { position, target, zoom } = JSON.parse(raw) as { position: number[]; target: number[]; zoom: number };
  const magnification = zoom / Math.hypot(...position.map((coordinate, index) => coordinate - target[index]!));
  return magnification > min && magnification < max ? magnification : false;
}

const browser = await chromium.launch({ channel: browserChannel });
try {
  for (const { name, ...options } of environments) {
    const context = await browser.newContext(options);
    try {
      for (const editor of editors) {
        const page = await context.newPage();
        const errors: string[] = [];
        let meshDelivered = false;
        const forestAssetUrl = new URL(forestMesh, origin).href;
        const successfulForestAsset = (value: string, status: number) => value === forestAssetUrl && status >= 200 && status < 400;
        const isRuntimeAsset = (value: string) => {
          const url = new URL(value);
          return url.origin === origin.origin && /\.wasm(?:\.gz\.bin)?$|\.m?js$|\.glb$/u.test(url.pathname);
        };
        page.on("pageerror", error => errors.push(error.message));
        page.on("request", request => {
          const url = new URL(request.url());
          if ((url.protocol === "http:" || url.protocol === "https:") && url.origin !== origin.origin) {
            errors.push(`Unexpected off-site request ${url.origin}${url.pathname}`);
          }
        });
        page.on("response", response => {
          if (successfulForestAsset(response.url(), response.status())) meshDelivered = true;
          if (response.status() >= 400 && isRuntimeAsset(response.url())) {
            errors.push(`${response.status()} ${new URL(response.url()).pathname}`);
          }
        });
        page.on("requestfailed", request => {
          const failure = request.failure()?.errorText;
          if (isRuntimeAsset(request.url()) && failure !== "net::ERR_ABORTED") {
            errors.push(`${failure} ${new URL(request.url()).pathname}`);
          }
        });
        try {
          const landing = await page.goto(origin.href);
          assert.ok(landing?.ok());
          assert.equal(await page.locator("html").getAttribute("lang"), options.locale.split("-")[0]);
          const link = page.getByRole("link", { name: editor.label });
          assert.ok(await link.locator("img").evaluate(async image => {
            if (!(image instanceof HTMLImageElement)) return false;
            await image.decode();
            return image.naturalWidth > 0 && image.naturalHeight > 0;
          }));
          const started = Date.now();
          if (options.hasTouch) await link.tap();
          else {
            await link.focus();
            await page.keyboard.press("Enter");
          }
          await page.waitForURL(new URL(`/${editor.route}/`, origin).href);
          const canvases = editor.surfaces.map(id => page.locator(`[data-surface-id="${id}"]:visible canvas`).first());
          const waitForCanvases = () => Promise.all(canvases.map(canvas => canvas.waitFor({ timeout: 45_000 })));
          await waitForCanvases();
          const openedInMs = Date.now() - started;
          if (!options.hasTouch && editor.world) {
            const selector = `[data-surface-id="${editor.world}"]`;
            const world = page.locator(`${selector}:visible`).first();
            await world.focus();
            const initial = await page.evaluate(worldMagnification, { selector });
            assert.ok(initial, editor.route);
            await world.press("Equal");
            const zoomedIn = await (await page.waitForFunction(worldMagnification, { selector, min: initial * 1.01 }, { timeout: 8000 })).jsonValue();
            assert.ok(zoomedIn, editor.route);
            await world.press("Minus");
            await page.waitForFunction(worldMagnification, { selector, max: zoomedIn * 0.99 }, { timeout: 8000 });
          }
          await page.goBack();
          await link.waitFor();
          await page.goForward();
          await waitForCanvases();
          await page.reload();
          await waitForCanvases();
          if (!options.hasTouch && editor.world) {
            const example = new URL(`/${editor.route}/`, origin);
            example.searchParams.set("example", forestExample);
            const [opened] = await Promise.all([
              page.goto(example.href),
              meshDelivered || page.waitForResponse(response => successfulForestAsset(response.url(), response.status()), { timeout: 45_000 }),
            ]);
            assert.ok(opened?.ok());
            await waitForCanvases();
            await page.waitForFunction(({ selector, mesh }) =>
              document.querySelector(selector)?.getAttribute("data-meshes-json")?.includes(mesh),
            { selector: `[data-surface-id="${editor.world}"]`, mesh: forestMesh },
            { timeout: 15_000 });
          }
          assert.deepEqual(errors, [], `${editor.route} on ${name}`);
          console.log(`${editor.route} mounted in ${openedInMs} ms on ${name} and reloaded`);
        } finally {
          await page.close();
        }
      }
    } finally {
      await context.close();
    }
  }
} finally {
  await browser.close();
}
