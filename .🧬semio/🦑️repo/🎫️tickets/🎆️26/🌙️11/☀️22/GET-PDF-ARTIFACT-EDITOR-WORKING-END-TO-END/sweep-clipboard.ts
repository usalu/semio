import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, fixtures, labels, reveal, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

/** 📋️ The system clipboard with real key presses (Cmd or Ctrl with C, X, V, never synthetic events): selected page text copied out, plain text and a screenshot pasted, an object copied, cut and pasted on the same and another page, and paste into an inspector field. Saved files are read by pymupdf.
 * A JPEG cannot be put on the clipboard by a page (Chromium writes only text, HTML and PNG), so only the PNG is covered.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file> [text paste image object field]` from the repo root, after `sweep-batch2.ts` built its fixtures. */
type Pane = Awaited<ReturnType<typeof session>>;
const tools = join(fixtures, "batch2", "tools.pdf");
const mod = process.platform === "darwin" ? "Meta" : "Control";
const words = await Bun.file(join(fixtures, "batch2", "words.json")).json() as Record<string, [number, number, number, number]>;
const facts = (path: string) => { const run = Bun.spawnSync([...python, "-c", "import sys,json,pymupdf\nd=pymupdf.open(sys.argv[1])\nprint(json.dumps({'texts':[p.get_text() for p in d],'images':[len(p.get_images()) for p in d],'title':d.metadata['title']}))", path], { stdout: "pipe", stderr: "pipe" }); return JSON.parse(run.stdout.toString() || '{"texts":[],"images":[],"title":""}') as { texts: string[]; images: number[]; title: string }; };
const saved = async (pane: Pane, name: string) => facts((await pane.save(name)).path);
const count = (text: string | undefined, part: string) => (text ?? "").split(part).length - 1;
const pause = (pane: Pane, ms = 3000) => pane.page.waitForTimeout(ms);
const clipboard = (pane: Pane) => pane.page.evaluate(() => navigator.clipboard.readText());

/** 🖱️ The CSS point of a point from the top left of page 1, mapped from its red marker (40..120). */
async function at(pane: Pane, x: number, y: number) {
  const box = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(node => {
    const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect();
    const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
    let x0 = 1e9, y0 = 1e9, x1 = -1;
    for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
      const i = (y * canvas.width + x) * 4;
      if (data[i]! > 240 && data[i + 1]! < 20 && data[i + 2]! < 20) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x + 1); }
    }
    const scale = rect.width / canvas.width;
    return { left: rect.left + x0 * scale, top: rect.top + y0 * scale, zoom: (x1 - x0) * scale / 80 };
  });
  return { x: box.left + (x - 40) * box.zoom, y: box.top + (y - 40) * box.zoom };
}
const middle = (word: [number, number, number, number]) => [(word[0] + word[2]) / 2, (word[1] + word[3]) / 2] as const;
const click = async (pane: Pane, x: number, y: number) => { const point = await at(pane, x, y); await pane.page.mouse.click(point.x, point.y); await pause(pane, 1500); };

async function withPane(browser: Browser, step: string, work: (pane: Pane) => Promise<void>) {
  const pane = await session(browser, "en-US", `clipboard-${step}`);
  try {
    await pane.context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(pane.page.url()).origin });
    await pane.open(tools);
    await pause(pane);
    await (await uiControl(pane.page, "pdf-view-fit-page")).click();
    await pause(pane);
    await pane.page.evaluate(() => navigator.clipboard.writeText(""));
    await work(pane);
    await pane.shot(`clipboard-${step}`);
    consoleVerdict(`clipboard ${step}`, pane);
  } finally { await pane.context.close(); }
}
const verdict = (step: string, pass: boolean, evidence: Record<string, unknown>) => verdicts.push({ step, pass, evidence });

const text = (browser: Browser) => withPane(browser, "text", async pane => {
  await (await uiControl(pane.page, "pdf-view-select-text")).click();
  await pause(pane);
  const quick = words.quick!, brown = words.brown!;
  const from = await at(pane, quick[0] + 0.5, middle(quick)[1]), to = await at(pane, brown[2] - 0.5, middle(brown)[1]);
  await pane.page.mouse.move(from.x, from.y);
  await pane.page.mouse.down();
  await pane.page.mouse.move(to.x, to.y, { steps: 10 });
  await pane.page.mouse.up();
  await pause(pane);
  await pane.page.keyboard.press(`${mod}+c`);
  await pause(pane);
  const held = await clipboard(pane);
  verdict("Cmd/Ctrl+C on selected page text puts it in the system clipboard", held === "quick brown", { held });
});

const paste = (browser: Browser) => withPane(browser, "paste", async pane => {
  await pane.page.evaluate(() => navigator.clipboard.writeText("Pasted plain text"));
  await click(pane, 450, 600);
  await pane.page.keyboard.press(`${mod}+v`);
  await pause(pane, 6000);
  const file = await saved(pane, "clipboard-pasted-text.pdf");
  verdict("Cmd/Ctrl+V puts plain text from the system clipboard on the page", count(file.texts[0], "Pasted plain text") === 1, { page1: file.texts[0], notices: (await pane.notices()).slice(-3) });
});

const image = (browser: Browser) => withPane(browser, "image", async pane => {
  await pane.page.evaluate(async () => {
    const canvas = Object.assign(document.createElement("canvas"), { width: 320, height: 200 }), context = canvas.getContext("2d")!;
    context.fillStyle = "#1e78d2"; context.fillRect(0, 0, 320, 200); context.fillStyle = "#e6a014"; context.fillRect(60, 50, 200, 100);
    const blob = await new Promise<Blob>(resolve => canvas.toBlob(done => resolve(done!), "image/png"));
    await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
  });
  await click(pane, 450, 600);
  await pane.page.keyboard.press(`${mod}+v`);
  await pause(pane, 10_000);
  const file = await saved(pane, "clipboard-pasted-png.pdf");
  verdict("Cmd/Ctrl+V puts a PNG from the system clipboard on the page", file.images.reduce((sum, value) => sum + value, 0) === 1, { images: file.images, notices: (await pane.notices()).slice(-3) });
});

const object = (browser: Browser) => withPane(browser, "object", async pane => {
  const line = words.quick!;
  await click(pane, ...middle(line));
  await pane.page.keyboard.press(`${mod}+c`);
  await pause(pane);
  const held = await clipboard(pane);
  await pane.page.keyboard.press(`${mod}+v`);
  await pause(pane, 5000);
  const copied = await saved(pane, "clipboard-object-pasted.pdf");
  verdict("an object copied with Cmd/Ctrl+C is pasted on the same page with Cmd/Ctrl+V", count(copied.texts[0], "quick") === 2, { held, page1: copied.texts[0] });
  await click(pane, ...middle(line));
  await pane.page.keyboard.press(`${mod}+x`);
  await pause(pane, 5000);
  const cut = await saved(pane, "clipboard-object-cut.pdf");
  verdict("Cmd/Ctrl+X removes the selected object", count(cut.texts[0], "quick") === 1, { page1: cut.texts[0] });
  await pane.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await pane.page.keyboard.press("PageDown");
  await pause(pane);
  const centre = await pane.page.locator(".semio-canvas-2d-host canvas").first().boundingBox();
  await pane.page.mouse.click(centre!.x + centre!.width / 2, centre!.y + centre!.height / 2);
  await pause(pane, 1500);
  await pane.page.keyboard.press(`${mod}+v`);
  await pause(pane, 5000);
  const moved = await saved(pane, "clipboard-object-other-page.pdf");
  verdict("the cut object is pasted on another page", count(moved.texts[1], "quick") === 1, { pages: moved.texts.map(value => value.slice(0, 80)) });
});

const field = (browser: Browser) => withPane(browser, "field", async pane => {
  await pane.page.evaluate(() => navigator.clipboard.writeText("Field Paste"));
  await pane.showTab("pdf.object");
  await reveal(pane.page, "pdf.object", '[id$="/pdf-page-title"]');
  const input = pane.page.getByRole("textbox", { name: labels.en.title, exact: true }).first();
  await input.click();
  await input.press(`${mod}+a`);
  await input.press(`${mod}+v`);
  const value = await input.inputValue();
  await input.press("Enter");
  await pause(pane);
  await input.press(`${mod}+a`);
  await pane.page.evaluate(() => navigator.clipboard.writeText(""));
  await input.press(`${mod}+c`);
  const copied = await clipboard(pane);
  const file = await saved(pane, "clipboard-field.pdf");
  verdict("paste into and copy out of an inspector field work, and the pasted title is saved without pasting an object", value === "Field Paste" && copied === "Field Paste" && file.title === "Field Paste" && count(file.texts[0], "Field Paste") === 0, { value, copied, title: file.title });
});

await runSteps(["text", "paste", "image", "object", "field"], { text, paste, image, object, field });
