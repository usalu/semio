/** 🎥️ Whether an edit moves a World camera the person never touched, on a built site in headless Chrome: place, gizmo move, delete and undo,
 * for the 3D or 5D block editor. Run: `bun 🧪️camera-steady-browser.ts <site folder> [block3d|block5d]`. */
import { mkdir, readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { chromium, type Page } from "playwright";

const site = resolve(process.argv[2] ?? "");
const out = join(import.meta.dirname, "🗑️generated", "camera-steady");
await mkdir(out, { recursive: true });
const TYPES: Record<string, string> = { ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".mjs": "text/javascript; charset=utf-8", ".json": "application/json", ".css": "text/css", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
  try {
    let path = decodeURIComponent(new URL(request.url ?? "/", "http://site").pathname);
    if (path.endsWith("/")) path += "index.html";
    const file = normalize(join(site, path));
    if (!file.startsWith(site + sep)) throw new Error("outside the site");
    const body = await readFile(file);
    response.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream", "cache-control": "no-store" });
    response.end(body);
  } catch {
    response.writeHead(404);
    response.end();
  }
});
await new Promise<void>((ready) => server.listen(0, "127.0.0.1", ready));
const url = `http://127.0.0.1:${(server.address() as { port: number }).port}/${process.argv[3] ?? "block3d"}/`;
const browser = await chromium.launch({ channel: "chrome", args: ["--renderer-process-limit=1"] });
const failures: string[] = [];
const check = (name: string, passed: boolean, note = "") => {
  console.log(`${passed ? "PASS" : "FAIL"} ${name}${note ? `: ${note}` : ""}`);
  if (!passed) failures.push(name);
};
const editor = process.argv[3] ?? "block3d";
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  const page: Page = await context.newPage();
  await page.goto(url);
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 90_000, state: "attached" });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  await page.locator("[data-surface-id] canvas").first().waitFor({ timeout: 45_000 });
  await page.waitForTimeout(6000);
  const surface = page.locator(`[data-surface-id="window:${editor}-world"]`);
  const box = (await surface.boundingBox())!;
  const read = async <T>(name: string) => JSON.parse((await surface.getAttribute(name)) || "null") as T;
  const count = async () => (await read<{ fullId: string }[]>("data-vortices-json")).filter((vortex) => vortex.fullId !== "__brush_preview__").length;
  const pose = async () => {
    const { position, target, zoom } = (await read<{ position: number[]; target: number[]; zoom: number }>("data-viewport-camera-json"))!;
    return JSON.stringify({ position, target, zoom, size: [box.width, (await surface.boundingBox())!.height] });
  };
  const hits = () => read<{ fullId: string; sx: number; sy: number }[]>("data-vortex-hits");
  const opening = await pose();
  console.log("opening", opening);
  let held = opening;
  const steady = async (name: string, outcome: () => Promise<string> = async () => "") => {
    await page.waitForTimeout(3000);
    const note = await outcome();
    const now = await pose();
    check(`${name} leaves the camera`, now === held, `${note}${now === held ? "" : ` now ${now}`}`);
    held = now;
  };
  const points = await hits();
  const middle = [box.x + points.reduce((sum, hit) => sum + hit.sx, 0) / points.length, box.y + points.reduce((sum, hit) => sum + hit.sy, 0) / points.length] as const;
  let total = await count();
  if (editor === "block3d") {
    await page.getByRole("button", { name: "Surface brush" }).click();
    await steady("choosing the brush");
    await page.mouse.move(...middle, { steps: 6 });
    await steady("hovering");
    await page.mouse.down();
    await page.mouse.up();
    await steady("placing", async () => `${total} -> ${await count()}`);
    await page.getByRole("button", { name: "Select", exact: true }).click();
    await steady("choosing Select");
  } else {
    await page.getByRole("menuitem", { name: "Actions", exact: true }).click();
    await page.getByRole("menuitem", { name: /Add Grip/u }).first().click();
    await steady("adding", async () => `${total} -> ${await count()}`);
  }
  total = await count();
  let handle: { kind: string; sx: number; sy: number } | undefined;
  for (const point of (await hits()).slice(0, 6)) {
    await page.mouse.click(box.x + point.sx, box.y + point.sy);
    await steady("selecting");
    handle = (await read<{ kind: string; sx: number; sy: number }[]>("data-gumball-hits"))?.find((entry) => entry.kind === "moveX");
    if (handle) break;
  }
  check("a gizmo handle is offered", handle !== undefined);
  const before = await surface.getAttribute("data-vortices-json");
  if (handle) {
    await page.mouse.move(box.x + handle.sx, box.y + handle.sy);
    await page.mouse.down();
    await page.mouse.move(box.x + handle.sx + 160, box.y + handle.sy + 90, { steps: 20 });
    await page.mouse.up();
  }
  await steady("moving by gizmo", async () => (handle && (await surface.getAttribute("data-vortices-json")) !== before ? "moved" : "NOT MOVED"));
  total = await count();
  await page.keyboard.press("Delete");
  await steady("deleting", async () => `${total} -> ${await count()}`);
  total = await count();
  await page.keyboard.press("ControlOrMeta+z");
  await steady("undoing", async () => `${total} -> ${await count()}`);
  await page.screenshot({ path: join(out, `${editor}.png`) });
  await page.mouse.move(...middle);
  await page.mouse.wheel(0, -400);
  await page.waitForTimeout(4000);
  const own = await pose();
  check("zooming changes the camera", own !== held);
  await page.reload();
  await page.locator("[data-surface-id] canvas").first().waitFor({ timeout: 90_000 });
  await page.waitForTimeout(8000);
  const again = await pose();
  const numbers = (text: string) => (text.match(/-?\d+(\.\d+)?/gu) ?? []).map(Number);
  check("the own camera survives a reload", numbers(again).length === numbers(own).length && numbers(again).every((value, at) => Math.abs(value - numbers(own)[at]!) < 1e-3), `${own} then ${again}`);
} finally {
  await browser.close();
  server.close();
}
console.log(failures.length ? `FAILED: ${failures.join("; ")}` : "all checks passed");
process.exit(failures.length ? 1 : 0);
