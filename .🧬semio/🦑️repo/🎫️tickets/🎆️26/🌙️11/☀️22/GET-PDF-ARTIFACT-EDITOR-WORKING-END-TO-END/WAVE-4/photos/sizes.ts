import type { Browser } from "playwright";
import { createRequire } from "node:module";
import { join } from "node:path";
import { consoleVerdict, fixtures, reload, root, runSteps, session, uiControl, verdicts } from "../../journey-kit.ts";
import { build, folder, oracle } from "../../wave3-fixtures.ts";

/** 📏️ Which picture sizes the served editor inserts: per file insert, saved bytes, undo, redo and reload. Steps: `<jpg|png>-<kilobytes>`, `phone-<megapixels>`, `alpha-<width>`.
 * Usage: `PDF_PANE_URL=<address> sh run-one.sh <name> WAVE-4/photos/sizes <step>...` from the ticket folder. */
type Pane = Awaited<ReturnType<typeof session>>;
await build();
const sharp = createRequire(join(root, "package.json"))("sharp") as typeof import("sharp");
const made = join(fixtures, "photo-sizes");
const QUADRANTS = [[220, 30, 30], [30, 180, 30], [30, 30, 220], [230, 210, 30]] as const;

function picture(width: number, height: number, spread: number, channels: 3 | 4 = 3) {
  const data = Buffer.alloc(width * height * channels);
  let seed = 1;
  for (let y = 0, at = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const color = QUADRANTS[(y < height / 2 ? 0 : 2) + (x < width / 2 ? 0 : 1)]!;
    for (let channel = 0; channel < 3; channel++) {
      seed = (seed * 48271) % 2147483647;
      data[at++] = Math.max(0, Math.min(255, color[channel]! + (spread ? (seed % (2 * spread)) - spread : 0)));
    }
    if (channels === 4) data[at++] = y % 2 ? 255 : 230;
  }
  return sharp(data, { raw: { width, height, channels } });
}

/** 🎯️ A file of about `kilobytes`: a 4:3 picture whose noise and size are searched until the encoding is within 8 percent. */
async function sized(format: "jpg" | "png", kilobytes: number): Promise<string> {
  const path = join(made, `${format}-${kilobytes}.${format}`);
  if (await Bun.file(path).exists()) return path;
  let width = Math.round(Math.sqrt(kilobytes * 1000 / (format === "jpg" ? 0.5 : 2.2) * 4 / 3));
  let bytes: Buffer = Buffer.alloc(0);
  for (let attempt = 0; attempt < 8; attempt++) {
    const source = picture(width, Math.round(width * 3 / 4), 40);
    bytes = await (format === "jpg" ? source.jpeg({ quality: 85 }) : source.png()).toBuffer();
    const ratio = kilobytes * 1000 / bytes.byteLength;
    if (ratio > 0.92 && ratio < 1.08) break;
    width = Math.round(width * Math.sqrt(ratio));
  }
  await Bun.write(path, bytes);
  return path;
}

async function fileOf(step: string): Promise<string> {
  const [kind, value] = step.split("-") as [string, string];
  if (kind === "jpg" || kind === "png") return sized(kind, Number(value));
  const path = join(made, `${step}.${kind === "alpha" ? "png" : "jpg"}`);
  if (await Bun.file(path).exists()) return path;
  if (kind === "alpha") await Bun.write(path, await picture(Number(value), Math.round(Number(value) * 3 / 4), 0, 4).png().toBuffer());
  else {
    const width = Math.round(Math.sqrt(Number(value) * 1e6 * 4 / 3));
    await Bun.write(path, await picture(width, Math.round(width * 3 / 4), 14).jpeg({ quality: 90 }).withMetadata({ orientation: 6 }).toBuffer());
  }
  return path;
}

const pageCanvas = (pane: Pane) => pane.page.locator(".semio-canvas-2d-host canvas").first();

/** 🎨️ Per page-marker colour its pixel count and CSS box on the page canvas (the canvas anywhere in the document, also in full screen). */
const marks = (pane: Pane) => pageCanvas(pane).evaluate(node => {
  const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect();
  const data = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height).data;
  const boxes = [0, 1, 2, 3].map(() => ({ count: 0, x0: 1e9, y0: 1e9, x1: -1 }));
  for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
    const i = (y * canvas.width + x) * 4, r = data[i]!, g = data[i + 1]!, b = data[i + 2]!;
    const found = r > 240 && g < 20 && b < 20 ? 0 : r < 20 && g > 185 && g < 225 && b < 20 ? 1 : r < 20 && g < 20 && b > 240 ? 2 : r > 240 && g < 20 && b > 240 ? 3 : -1;
    if (found < 0) continue;
    const box = boxes[found]!;
    box.count++; box.x0 = Math.min(box.x0, x); box.y0 = Math.min(box.y0, y); box.x1 = Math.max(box.x1, x + 1);
  }
  const scale = rect.width / canvas.width;
  return boxes.map(box => ({ count: box.count, left: rect.left + box.x0 * scale, top: rect.top + box.y0 * scale, width: (box.x1 - box.x0) * scale }));
});
/** 🔬️ Median colour class of the four quadrants of the box placed 150..450 by 342..642 points from the top left. */
async function quadrants(pane: Pane) {
  const red = (await marks(pane))[0]!;
  if (red.count < 50) return null;
  const zoom = red.width / 80;
  const points = [[225, 417], [375, 417], [225, 567], [375, 567]].map(([x, y]) => ({ x: red.left + (x! - 40) * zoom, y: red.top + (y! - 40) * zoom }));
  return pageCanvas(pane).evaluate((node, points) => {
    const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect(), context = canvas.getContext("2d")!;
    return points.map(point => {
      const data = context.getImageData(Math.round((point.x - rect.left) * canvas.width / rect.width) - 6, Math.round((point.y - rect.top) * canvas.height / rect.height) - 6, 13, 13).data;
      const sum = [0, 0, 0];
      for (let i = 0; i < data.length; i += 4) for (let channel = 0; channel < 3; channel++) sum[channel]! += data[i + channel]!;
      const [r, g, b] = sum.map(value => value / (data.length / 4)) as [number, number, number];
      if (Math.max(r, g, b) - Math.min(r, g, b) < 50) return r > 235 && g > 235 && b > 235 ? "white" : "grey";
      return r > 150 && g > 150 && b < 130 ? "yellow" : r >= g && r >= b ? "red" : g >= b ? "green" : "blue";
    });
  }, points);
}

const pause = (pane: Pane, ms: number) => pane.page.waitForTimeout(ms);
const fit = async (pane: Pane) => { await (await uiControl(pane.page, "pdf-view-fit-page")).click(); await pause(pane, 3000); };
async function saved(pane: Pane, name: string, file: string, count: string) {
  const result = await pane.save(name, 180_000).catch(error => ({ path: "", bytes: new Uint8Array(), error: String(error).slice(0, 200) }));
  return result.bytes.byteLength > 0 ? oracle("image", result.path, file, count) : { ok: false, output: "error" in result ? result.error : "empty download" };
}

async function measure(browser: Browser, step: string) {
  const file = await fileOf(step);
  const bytes = Bun.file(file).size;
  const pane = await session(browser, "en-US", step);
  const verdict = (name: string, pass: boolean, evidence: Record<string, unknown> = {}) => verdicts.push({ step: `${step} (${bytes} B): ${name}`, pass, evidence });
  try {
    pane.page.on("dialog", dialog => { verdict("asks before reducing", true, { message: dialog.message() }); void dialog.accept(); });
    const opened = await pane.open(join(folder, "pages.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(`open failed: ${opened.notice}`);
    await pause(pane, 4000);
    await fit(pane);
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), pane.act("insert-image", { page: "1", x: "150", y: "150", width: "300", height: "300" })]);
    const started = Date.now();
    await chooser.setFiles(file);
    let outcome = "nothing within 90 s";
    for (const deadline = started + 90_000; Date.now() < deadline; await pause(pane, 1000)) {
      const refused = (await pane.notices()).find(notice => /import-failed|refused|too large|limit|WorkLimit/iu.test(notice));
      if (refused) { outcome = refused.slice(0, 220); break; }
      if (new Set(await quadrants(pane)).size === 4) { outcome = "shown"; break; }
    }
    verdict("inserted and shown", outcome === "shown", { outcome, milliseconds: Date.now() - started });
    if (outcome !== "shown") return;
    const inserted = await saved(pane, `${step}.pdf`, file, "1");
    verdict("saved with the file's bytes", inserted.ok, { reader: inserted.output });
    await pane.press("undo");
    await pause(pane, 5000);
    const undone = await saved(pane, `${step}-undone.pdf`, file, "0");
    await pane.press("redo");
    await pause(pane, 5000);
    const redone = await saved(pane, `${step}-redone.pdf`, file, "1");
    verdict("one undo removes it, one redo brings it back", undone.ok && redone.ok, { undone: undone.output, redone: redone.output });
    await pause(pane, 5000);
    await reload(pane.page);
    const kept = await saved(pane, `${step}-reloaded.pdf`, file, "1");
    verdict("still there after a reload", kept.ok, { reader: kept.output });
  } finally {
    consoleVerdict(step, pane, /./u);
    await pane.context.close();
  }
}

const steps = Object.fromEntries(process.argv.slice(2).map(step => [step, (browser: Browser) => measure(browser, step)]));
await runSteps(Object.keys(steps), steps);
