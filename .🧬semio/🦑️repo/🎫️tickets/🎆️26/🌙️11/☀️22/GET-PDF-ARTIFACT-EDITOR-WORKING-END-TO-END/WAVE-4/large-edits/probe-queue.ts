import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "../../command-python.ts";
import { fixtures, runSteps, session, verdicts } from "../../journey-kit.ts";

/** ⌨️ One arrow press moves the selected word by one step; then an arrow key is held for two seconds (a press every 30 ms),
 * and undo is pressed right after. The saved file is read by PyMuPDF: 50 separate presses are 50 steps on screen, in the stored record and in the saved file; a held key never piles up (it stops with the release) and undo takes back one.
 * Usage: `PDF_PANE_URL=<site> sh run-one.sh edit-queue WAVE-4/large-edits/probe-queue` */
const left = (path: string): number => {
  const run = Bun.spawnSync([...python, "-c", "import sys,fitz\nprint(min(r.x0 for r in fitz.open(sys.argv[1])[0].search_for('quick')))", path], { stdout: "pipe", stderr: "pipe" });
  return run.exitCode === 0 ? Number(run.stdout.toString()) : Number.NaN;
};

async function held(browser: Browser) {
  const pane = await session(browser, "en-US", "edit-queue");
  const lines: string[] = [], evidence: Record<string, unknown> = {};
  pane.page.on("console", message => { if (/stale|refused|interactive-job|queue/u.test(message.text())) lines.push(message.text().slice(0, 200)); });
  try {
    const opened = await pane.open(join(fixtures, "batch2", "tools.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.page.waitForTimeout(3000);
    const words = await Bun.file(join(fixtures, "batch2", "words.json")).json() as Record<string, number[]>;
    const marker = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(node => {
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
    const quick = words.quick!;
    await pane.page.mouse.click(marker.left + ((quick[0]! + quick[2]!) / 2 - 40) * marker.zoom, marker.top + ((quick[1]! + quick[3]!) / 2 - 40) * marker.zoom);
    await pane.page.waitForTimeout(3000);
    const place = async (name: string) => { await pane.page.waitForTimeout(2000); return left((await pane.save(`${name}.pdf`, 60_000)).path); };
    const start = await place("start");
    await pane.page.keyboard.press("ArrowRight");
    const one = await place("one");
    const step = one - start;
    for (let index = 0; index < 50; index += 1) { await pane.page.keyboard.press("ArrowRight"); await pane.page.waitForTimeout(30); }
    await pane.page.waitForTimeout(60_000);
    const fifty = await place("fifty");
    const settled = async () => { await pane.page.keyboard.press("Escape"); await pane.page.waitForTimeout(8000); return pane.canvasHash(); };
    const shown = await settled();
    await pane.page.reload();
    await pane.page.waitForTimeout(20_000);
    const reloaded = await settled();
    const stored = await place("stored");
    Object.assign(evidence, { step, fiftyInFile: (fifty - one) / step, fiftyAfterReload: (stored - one) / step, screenEqualsStored: JSON.stringify(shown) === JSON.stringify(reloaded) });
    await pane.page.mouse.click(marker.left + ((quick[0]! + quick[2]!) / 2 - 40) * marker.zoom + (stored - start) * marker.zoom, marker.top + ((quick[1]! + quick[3]!) / 2 - 40) * marker.zoom);
    await pane.page.waitForTimeout(3000);
    let presses = 0;
    const from = Date.now();
    while (Date.now() - from < 2000) { await pane.page.keyboard.down("ArrowRight"); presses += 1; await pane.page.waitForTimeout(30); }
    await pane.page.keyboard.up("ArrowRight");
    await pane.page.waitForTimeout(4000);
    const released = await place("released");
    await pane.page.waitForTimeout(10_000);
    const after = await place("held");
    await pane.page.keyboard.press(process.platform === "darwin" ? "Meta+z" : "Control+z");
    const undone = await place("undone");
    Object.assign(evidence, { repeats: presses, heldSteps: (after - stored) / step, stepsLongAfterRelease: (after - released) / step, afterUndo: (after - undone) / step });
  } catch (error) {
    evidence.error = String(error).slice(0, 400);
    await pane.shot("queue-failed").catch(() => undefined);
  } finally {
    evidence.notices = (await pane.notices().catch(() => [])).slice(-4);
    evidence.console = lines.slice(0, 8);
    console.log(`TIMING edit-queue ${JSON.stringify(evidence)}`);
    verdicts.push({ step: "50 presses are 50 steps on screen, stored and saved; a held key stops with its release; undo takes back one", pass: Math.abs((evidence.fiftyInFile as number) - 50) < 0.5 && Math.abs((evidence.fiftyAfterReload as number) - 50) < 0.5 && evidence.screenEqualsStored === true && (evidence.heldSteps as number) >= 1 && Math.abs(evidence.stepsLongAfterRelease as number) < 0.5 && Math.abs((evidence.afterUndo as number) - 1) < 0.5, evidence });
    await pane.context.close();
  }
}

await runSteps(["held"], { held });
