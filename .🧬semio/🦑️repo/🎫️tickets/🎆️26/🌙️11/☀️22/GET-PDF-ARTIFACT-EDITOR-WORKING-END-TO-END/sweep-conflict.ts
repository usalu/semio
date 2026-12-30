import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { fixtures, out, reload, runSteps, session, storedRecords, verdicts } from "./journey-kit.ts";

/** ⚔️ A stored history holding an operation that no longer applies when replayed, for the old against new replay comparison: two
 * tabs edit one square; tab 1 takes back an own step and deletes the square, tab 2 moves it once more. `live` lets the tabs
 * hear each other, `stale` mutes tab 2's listener so it still shows the square after tab 1 deleted it. The record counts only
 * if something shows that an operation was refused or could not apply; otherwise it is reported as not proven.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file> [live stale]` from the repo root.
 * @see ./export-replay-archives.py */
const folder = join(fixtures, "conflict"), path = join(folder, "square.pdf");
const run = (args: string[]) => { const done = Bun.spawnSync([...python, ...args]); return { ok: done.exitCode === 0, output: `${done.stdout}${done.stderr}`.trim() }; };
if (!run(["-c", "import sys,pathlib,pymupdf\nf=pathlib.Path(sys.argv[1]);f.parent.mkdir(parents=True,exist_ok=True)\nd=pymupdf.open();p=d.new_page(width=612,height=792)\np.draw_rect(pymupdf.Rect(200,300,260,360),color=None,fill=(0,0,1));p.insert_text((72,100),'Conflict',fontsize=24);d.save(str(f))", path]).ok) throw new Error("fixture failed");
const inFile = (file: string) => run(["-c", "import sys,json,pymupdf\np=pymupdf.open(sys.argv[1])[0]\nr=[d['rect'] for d in p.get_drawings() if d.get('fill')==(0.0,0.0,1.0)]\nprint(json.dumps({'square':[round(r[0].x0,1),round(r[0].y0,1)] if r else None,'text':' '.join(p.get_text().split())}))", file]).output;
const REFUSED = /refus|reject|not appl|could not apply|cannot apply|skipp|no such|unknown (object|node|element)|missing (object|target)|conflict|replay/iu;

type Pane = Awaited<ReturnType<typeof session>>;
const square = (pane: Pane) => pane.page.evaluate(() => {
  const node = document.querySelector(".semio-canvas-2d-host canvas");
  if (!node) return null;
  const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect();
  const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
  let x0 = 1e9, y0 = 1e9, x1 = -1, y1 = -1;
  for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
    const i = (y * canvas.width + x) * 4;
    if (data[i]! < 20 && data[i + 1]! < 20 && data[i + 2]! > 240) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); }
  }
  const scale = rect.width / canvas.width;
  return x1 < 0 ? null : { x: rect.left + (x0 + x1) / 2 * scale, y: rect.top + (y0 + y1) / 2 * scale };
});

async function conflict(browser: Browser, variant: "live" | "stale") {
  const first = await session(browser, "en-US", `conflict-${variant}-1`);
  const lines: string[] = [];
  const listen = (tab: string, pane: Pane) => pane.page.on("console", entry => { if (REFUSED.test(entry.text())) lines.push(`${tab}: ${entry.text().slice(0, 300)}`); });
  listen("tab1", first);
  const evidence: Record<string, unknown> = { variant };
  let proven = false;
  try {
    const shown = async (pane: Pane) => { for (const deadline = Date.now() + 120_000; Date.now() < deadline; await pane.page.waitForTimeout(500)) if (await square(pane)) return true; return false; };
    const move = async (pane: Pane, key: string) => {
      await pane.page.bringToFront();
      const at = await square(pane);
      if (!at) return "no square on screen";
      await pane.page.mouse.click(at.x, at.y);
      await pane.page.waitForTimeout(2000);
      await pane.page.keyboard.press(key);
      await pane.page.waitForTimeout(4000);
      return "pressed";
    };
    await first.open(path);
    await first.page.waitForTimeout(4000);
    evidence.draw = (await first.insertText("Earlier step", "1")).visible;
    evidence.tab1Moves = [await move(first, "Shift+ArrowRight"), await move(first, "Shift+ArrowDown")];
    if (variant === "stale") await first.context.route("**/*.js", async route => {
      const response = await route.fetch();
      await route.fulfill({ response, body: `Object.defineProperty(BroadcastChannel.prototype, "onmessage", { set() {} });\n${await response.text()}` });
    });
    const second = await session(browser, "en-US", `conflict-${variant}-2`, undefined, { context: first.context });
    listen("tab2", second);
    if (!await second.page.waitForFunction(() => document.title.includes("square"), undefined, { timeout: 30_000 }).then(() => true, () => false)) {
      const band = second.page.locator("[data-semio-recent-documents]");
      const wanted = (await band.locator("select option").allTextContents()).find(option => option.includes("square"));
      evidence.tab2FromList = wanted ?? "not listed";
      if (wanted) { await band.locator("select").selectOption({ label: wanted }); await band.getByRole("button", { name: "Open", exact: true }).click(); }
    }
    evidence.tab2Shows = await shown(second);
    evidence.tab2Moves = await move(second, "Shift+ArrowLeft");
    await first.page.bringToFront();
    await first.press("undo").catch(error => String(error));
    await first.page.waitForTimeout(5000);
    const at = await square(first);
    if (at) { await first.page.mouse.click(at.x, at.y); await first.page.waitForTimeout(2000); await first.page.keyboard.press("Delete"); await first.page.waitForTimeout(5000); }
    evidence.deletedInTab1 = at !== null && await square(first) === null;
    evidence.tab2StillShowsSquare = await square(second) !== null;
    evidence.tab2AfterDelete = await move(second, "Shift+ArrowUp");
    evidence.banners = await Promise.all([first, second].map(pane => pane.page.locator("[data-semio-tab-conflict]").textContent({ timeout: 2000 }).catch(() => null)));
    const saveOf = (pane: Pane, name: string) => pane.save(name, 180_000).then(file => inFile(file.path), error => `save failed: ${String(error).slice(0, 150)}`);
    evidence.fileTab1 = await saveOf(first, `conflict-${variant}-tab1.pdf`);
    evidence.fileTab2 = await saveOf(second, `conflict-${variant}-tab2.pdf`);
    await second.page.close();
    if (variant === "stale") await first.context.unroute("**/*.js");
    await first.page.bringToFront();
    await reload(first.page);
    await first.page.waitForTimeout(15_000);
    evidence.fileAfterReload = await saveOf(first, `conflict-${variant}-after-reload.pdf`);
    evidence.notices = (await first.notices()).slice(-5);
    const dump = join(out, `conflict-${variant}.json`);
    await Bun.write(dump, JSON.stringify(await storedRecords(first.page)));
    const generated = join(import.meta.dir, "🗑️generated");
    evidence.exported = run([join(import.meta.dir, "export-replay-archives.py"), generated, `conflict-${variant}=${dump.slice(generated.length + 1)}`]).output.slice(-300);
    // Proof: the console names a refusal, or both tabs' edits are in one history although the square they moved is gone.
    const goneAfterReload = String(evidence.fileAfterReload).includes('"square": null');
    const tab2InHistory = evidence.tab2AfterDelete === "pressed" && goneAfterReload && evidence.deletedInTab1 === true && evidence.tab2StillShowsSquare === true;
    evidence.consoleRefusals = lines.slice(0, 12);
    proven = lines.some(line => /refus|reject|not appl|cannot apply|could not apply|skipp/iu.test(line)) || tab2InHistory;
  } catch (error) {
    evidence.error = String(error).slice(0, 400);
  } finally {
    verdicts.push({ step: `${variant}: the stored history holds an operation that can no longer apply`, pass: proven, evidence });
    console.log(`TIMING conflict-${variant} ${JSON.stringify(evidence)}`);
    await first.context.close();
  }
}

await runSteps(["live", "stale"], { live: browser => conflict(browser, "live"), stale: browser => conflict(browser, "stale") });
