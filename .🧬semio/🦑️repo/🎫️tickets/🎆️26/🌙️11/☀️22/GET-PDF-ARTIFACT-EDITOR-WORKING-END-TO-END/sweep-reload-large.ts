import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { workerProfilePort, workerProfiles } from "./worker-phase-profile.ts";
import { fixtures, out, reload, runSteps, session, storedSizes, uiControl, verdicts } from "./journey-kit.ts";

/** 🔁️ Documents above 1 MiB across a reload: PDFs of 0.9, 1.2, 3 and 8 MB of incompressible content, and a small one whose history grows past 1 MiB. One small edit, wait until it is stored, reload; then it must open with the edit, take a further edit and Save; with the time to open and the stored sizes.
 * Usage: `PDF_PANE_URL=<static site> PDF_JOURNEY_OUT=<name> repo <this file> [900k 1200k 3m 8m history]` from the repo root.
 * @see ./reload-large-fixtures.py */
type Pane = Awaited<ReturnType<typeof session>>;
const folder = join(fixtures, "reload-large");
const profilePort = workerProfilePort(process.env);
const run = (args: string[]) => { const done = Bun.spawnSync([...python, ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: done.exitCode === 0, output: done.stdout.toString().trim(), error: done.stderr.toString().slice(-400) }; };
if (!await Bun.file(join(folder, "reload-history.pdf")).exists()) {
  const built = run([join(import.meta.dir, "reload-large-fixtures.py"), folder]);
  if (!built.ok) throw new Error(built.error);
}
const REFUSED = /plugin\.document-load\.(?:incomplete|fault|failed|cancelled)|archive parent pair must hold/u;
const read = (file: string, source: string, markers: string[], size: string) => {
  const structured = ["1200k", "3m", "8m"].includes(size);
  const done = run([join(import.meta.dir, "reload-large-oracle.py"), ...(structured ? ["--json", size, source, file] : [source, file, ...markers])]);
  if (!done.ok) return { ok: false, output: done.error };
  if (!structured) return { ok: true, output: done.output };
  try { return { ok: true, witness: JSON.parse(done.output) }; }
  catch { return { ok: false, output: "invalid structured oracle output" }; }
};
const painted = (pane: Pane) => pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(node => {
  const canvas = node as HTMLCanvasElement;
  const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
  let red = 0;
  for (let i = 0; i < data.length; i += 4) if (data[i]! > 240 && data[i + 1]! < 20 && data[i + 2]! < 20) red++;
  return red > 100;
}).catch(() => false);
const largest = (sizes: Record<string, number>) => Math.max(0, ...Object.values(sizes));
const save = (pane: Pane, name: string) => pane.save(name, 240_000).then(file => ({ path: file.path, error: "" }), error => ({ path: "", error: String(error).slice(0, 250) }));

/** ⏳️ Waits until the stored sizes stay the same for eight seconds. */
async function stored(pane: Pane, ms = 120_000) {
  let last = await storedSizes(pane.page), since = Date.now();
  for (const deadline = Date.now() + ms; Date.now() < deadline && Date.now() - since < 8000;) {
    await pane.page.waitForTimeout(1000);
    const next = await storedSizes(pane.page);
    if (JSON.stringify(next) !== JSON.stringify(last)) [last, since] = [next, Date.now()];
  }
  return last;
}

async function reloadLarge(browser: Browser, name: string) {
  const path = join(folder, `reload-${name}.pdf`);
  const pane = await session(browser, "en-US", `reload-${name}`);
  const report: Record<string, unknown> = { size: name, fileBytes: Bun.file(path).size };
  const refused: string[] = [];
  const memory: { phase: string; elapsedMs: number; bytes: number; budget: number }[] = [];
  let phase = "open";
  const observedFrom = performance.now();
  pane.page.on("console", message => {
    const text = message.text();
    if (REFUSED.test(text)) refused.push(text.slice(0, 300));
    const reading = /guest linear memory at (\d+) B.*of the (\d+) B budget/u.exec(text.split("\n", 1)[0]!);
    if (reading && memory.length < 16) memory.push({ phase, elapsedMs: Math.round(performance.now() - observedFrom), bytes: Number(reading[1]), budget: Number(reading[2]) });
  });
  let profile: Awaited<ReturnType<typeof workerProfiles>> | undefined;
  let pass = false, loads = 0;
  pane.page.on("framenavigated", frame => { if (frame === pane.page.mainFrame()) loads++; });
  try {
    if (profilePort !== undefined) profile = await workerProfiles(profilePort);
    const opened = await pane.open(path, 300_000);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.page.waitForTimeout(4000);
    await (await uiControl(pane.page, "pdf-view-fit-page")).click();
    await pane.showTab("pdf.object");
    await profile?.("open");
    phase = "edit";
    const markers = ["Edit one"];
    report.edit = (await pane.insertText("Edit one", "1")).visible;
    await profile?.("first-edit");
    phase = "checkpoint";
    let sizes = await stored(pane);
    if (name === "history") {
      // Long texts, alternating, until the stored record passes 1 MiB.
      let edits = 0;
      for (; edits < 150 && largest(sizes) < 1_150_000; ) {
        phase = "edit";
        for (let index = 0; index < 5; index++, edits++) await pane.insertText(`H${edits} ${"history filler ".repeat(1300)}`.slice(0, 19_000), "1").catch(() => undefined);
        phase = "checkpoint";
        sizes = await stored(pane, 30_000);
        console.log(`TIMING history-edits ${edits} ${largest(sizes)}`);
      }
      report.historyEdits = edits;
    }
    report.storedBytes = sizes;
    report.largestStored = largest(sizes);
    if (process.env.PDF_JOURNEY_TRACE_RECEIVING_SAMPLE === "1") {
      await pane.page.evaluate(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
    }
    await profile?.("archive-checkpoint");
    phase = "reload";
    const started = performance.now();
    await reload(pane.page);
    let shown = false;
    while (performance.now() - started < 180_000) {
      if (await painted(pane) && await pane.shows("Edit one", 1000)) { shown = true; break; }
      if (await pane.page.locator("[data-semio-reopen-skipped]").count()) break;
      await pane.page.waitForTimeout(500);
    }
    report.openAfterReloadMs = Math.round(performance.now() - started);
    await profile?.("restore");
    report.opensWithEdit = shown;
    report.storedBytesAfterReload = await storedSizes(pane.page);
    await pane.shot(`reload-${name}`);
    if (!shown) {
      report.pageLoadsSinceOpen = loads;
      report.seen = await pane.page.evaluate(() => ({
        bands: [...document.querySelectorAll("[data-semio-reopen-skipped],[data-semio-recent-documents],[data-semio-tab-conflict],[data-semio-transient-notice],[role=alert]")].map(band => (band.textContent ?? "").trim().slice(0, 240)),
        pages: (document.querySelector('[data-ui-node-key="pdf-view-page-count"]')?.textContent ?? "").trim(),
      })).catch(error => String(error).slice(0, 200));
      return;
    }
    await pane.showTab("pdf.object");
    phase = "save";
    report.furtherEdit = await pane.insertText("Edit two", "1").then(result => result.visible, error => String(error).slice(0, 200));
    const file = await save(pane, `reload-${name}.pdf`);
    report.saved = file.path ? read(file.path, path, [...markers, "Edit two"], name) : { ok: false, output: file.error };
    pass = report.edit === true && report.opensWithEdit === true && report.furtherEdit === true && (report.saved as { ok: boolean }).ok && refused.length === 0 && pane.faults.length === 0;
  } catch (error) {
    report.error = String(error).slice(0, 300);
  } finally {
    await profile?.(phase, join(out, `reload-${name}-profiles.json`)).catch(error => { report.profileError = String(error); pass = false; });
    report.phase = pass ? "complete" : phase;
    report.linearMemory = memory;
    report.refused = refused.slice(0, 2);
    report.faults = pane.faults.slice(-6).map(fault => fault.slice(0, 1800));
    report.notices = (await pane.notices().catch(() => [] as string[])).slice(-4);
    verdicts.push({ step: `reload ${name}: opens after a reload with the edit, takes another and saves`, pass, evidence: report });
    console.log(`TIMING reload-${name} ${JSON.stringify(report)}`);
    await pane.context.close();
  }
}

const names = ["900k", "1200k", "3m", "8m", "history"];
await runSteps(names, Object.fromEntries(names.map(name => [name, (browser: Browser) => reloadLarge(browser, name)])), profilePort === undefined ? [] : [`--remote-debugging-port=${profilePort}`]);
