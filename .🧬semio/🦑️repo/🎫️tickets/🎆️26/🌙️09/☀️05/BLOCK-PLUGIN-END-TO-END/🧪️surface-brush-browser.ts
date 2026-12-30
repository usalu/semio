/** 🖌️ The surface brush of the 3D block editor on a built site in headless Chrome with a real pointer: preview, leave, placement, a click on
 * empty space and a control laid over the scene. Run: `bun 🧪️surface-brush-browser.ts <site folder>`; screenshots land in `🗑️generated/surface-brush`. */
import { mkdir, readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { chromium, type Page } from "playwright";

const site = resolve(process.argv[2] ?? "");
const out = join(import.meta.dirname, "🗑️generated", "surface-brush");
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
const url = `http://127.0.0.1:${(server.address() as { port: number }).port}/block3d/`;
const browser = await chromium.launch({ channel: "chrome", args: ["--renderer-process-limit=1"] });
const failures: string[] = [];
const check = (name: string, passed: boolean, note = "") => {
  console.log(`${passed ? "PASS" : "FAIL"} ${name}${note ? `: ${note}` : ""}`);
  if (!passed) failures.push(name);
};
type Vortex = { fullId: string; vortexKind: string; position: number[]; direction: number[] };
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  const page: Page = await context.newPage();
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message.slice(0, 300)));
  page.on("console", (message) => { if (message.type() === "error") errors.push(message.text().slice(0, 300)); });
  await page.goto(url);
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 90_000, state: "attached" });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  await page.locator("[data-surface-id] canvas").first().waitFor({ timeout: 45_000 });
  await page.waitForTimeout(4000);
  const surface = page.locator('[data-surface-id="window:block3d-world"]');
  const box = (await surface.boundingBox())!;
  const read = async <T>(name: string) => JSON.parse((await surface.getAttribute(name)) || "[]") as T;
  const vortices = async () => (await read<Vortex[]>("data-vortices-json")).filter((vortex) => vortex.fullId !== "__brush_preview__");
  const preview = async () => (await read<Vortex[]>("data-vortices-json")).find((vortex) => vortex.fullId === "__brush_preview__");
  const hits = await read<{ sx: number; sy: number }[]>("data-vortex-hits");
  const middle = [box.x + hits.reduce((sum, hit) => sum + hit.sx, 0) / hits.length, box.y + hits.reduce((sum, hit) => sum + hit.sy, 0) / hits.length] as const;
  const empty = [box.x + 120, box.y + box.height * 0.75] as const;
  const before = (await vortices()).length;
  await page.getByRole("button", { name: "Surface brush" }).click();
  await page.waitForTimeout(1500);
  for (let step = 0; step <= 8; step++) {
    await page.mouse.move(middle[0] - 40 + step * 5, middle[1] + step * 2);
    await page.waitForTimeout(80);
  }
  await page.waitForTimeout(2000);
  const shown = await preview();
  check("hover shows a preview", shown !== undefined, shown ? `at ${shown.position.map((value) => value.toFixed(3))} normal ${shown.direction}` : "");
  await page.screenshot({ path: join(out, "1-preview.png") });
  await page.mouse.move(...empty, { steps: 6 });
  await page.waitForTimeout(2000);
  check("leaving the surface removes the preview", (await preview()) === undefined);
  await page.mouse.click(...empty);
  await page.waitForTimeout(1500);
  const refusal = (await page.locator('[data-slot="surface-brush-refusal"]').textContent()) ?? "";
  check("a click on empty space says why", refusal.length > 0 && (await vortices()).length === before, refusal);
  await page.screenshot({ path: join(out, "2-refusal.png") });
  await page.mouse.move(middle[0], middle[1], { steps: 6 });
  await page.waitForTimeout(1500);
  await page.mouse.down();
  await page.mouse.up();
  await page.waitForTimeout(4000);
  const placed = await vortices();
  check("a click on the part places one connection point", placed.length === before + 1, `${before} -> ${placed.length}, kind ${placed.at(-1)?.vortexKind} at ${placed.at(-1)?.position.map((value) => value.toFixed(3))}`);
  await page.screenshot({ path: join(out, "3-placed.png") });
  await page.getByRole("button", { name: "Select", exact: true }).click();
  await page.waitForTimeout(2000);
  check("switching to Select removes the preview", (await preview()) === undefined);
  check("no page errors", errors.length === 0, errors.slice(0, 3).join(" | "));
} finally {
  await browser.close();
  server.close();
}
console.log(failures.length ? `FAILED: ${failures.join("; ")}` : "all checks passed");
process.exit(failures.length ? 1 : 0);
