import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "../../command-python.ts";
import { fixtures, runSteps, session, uiControl, verdicts, out } from "../../journey-kit.ts";

/** 🛑️ Two rounds of: an edit saved long before, an edit made just before a 1 MiB attachment, Cancel, "Keep waiting",
 * Cancel, "Reopen", Save. The saved file is read by PyMuPDF: the earlier edits are there, the attachment is not.
 * Usage: `PDF_PANE_URL=<site> sh run-one.sh cancel-reopen WAVE-4/large-edits/probe-cancel` */
const read = (path: string) => {
  const run = Bun.spawnSync([...python, "-c", "import sys,json,fitz\nd=fitz.open(sys.argv[1])\nprint(json.dumps({'text':' '.join(p.get_text() for p in d),'attachments':d.embfile_count(),'pages':d.page_count}))", path], { stdout: "pipe", stderr: "pipe" });
  return run.exitCode === 0 ? JSON.parse(run.stdout.toString()) as { text: string; attachments: number; pages: number } : { text: run.stderr.toString().slice(-300), attachments: -1, pages: -1 };
};

async function rounds(browser: Browser) {
  const pane = await session(browser, "en-US", "cancel-reopen");
  const lines: string[] = [];
  let started = Date.now();
  pane.page.on("console", message => { if (message.type() === "warning" || message.type() === "error") lines.push(`+${((Date.now() - started) / 1000).toFixed(1)} ${message.text().slice(0, 300)}`); });
  const file = join(out, "attachment-1024k.bin");
  await Bun.write(file, new Uint8Array(1024 * 1024).map((_, at) => at & 255));
  const band = () => pane.page.locator("[data-semio-command-stall]").first().innerText({ timeout: 1000 }).catch(() => "");
  const cancel = () => pane.page.locator("[data-semio-command-stall-cancel]").first().click({ timeout: 120_000 });
  const asked = async () => {
    const from = Date.now();
    await pane.page.locator("[data-semio-command-stall-reopen]").first().waitFor({ timeout: 120_000 });
    return { seconds: (Date.now() - from) / 1000, text: await band() };
  };
  try {
    const opened = await pane.open(join(fixtures, "batch2", "tools.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.page.waitForTimeout(3000);
    const kept: string[] = [];
    for (const round of ["ONE", "TWO"]) {
      const evidence: Record<string, unknown> = {};
      try {
        await pane.showTab("pdf.object");
        await pane.insertText(`EARLIER ${round}`, "1");
        await pane.page.waitForTimeout(8000);
        evidence.saveBefore = await pane.save(`before-${round}.pdf`, 60_000).then(saved => read(saved.path).text.includes(`EARLIER ${round}`), error => String(error).slice(0, 200));
        await pane.showTab("pdf.object");
        const last = await pane.insertText(`LAST ${round}`, "1").then(result => result.visible, error => String(error).slice(0, 200));
        const editedAt = Date.now();
        evidence.lastEditVisible = last;
        await pane.showTab("pdf.attachments");
        const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), uiControl(pane.page, "pdf-attachments-add").then(control => control.click())]);
        started = Date.now();
        await chooser.setFiles(file);
        evidence.secondsFromLastEditToAttach = (started - editedAt) / 1000;
        await cancel();
        evidence.firstQuestion = await asked();
        await pane.shot(`${round}-asks`);
        await pane.page.locator("[data-semio-command-stall-wait]").first().click();
        await pane.page.waitForTimeout(5000);
        evidence.afterKeepWaiting = await band();
        await cancel();
        evidence.secondQuestion = await asked();
        await pane.page.locator("[data-semio-command-stall-reopen]").first().click();
        await pane.page.waitForTimeout(25_000);
        evidence.bandAfterReopen = await band();
        evidence.notices = (await pane.notices()).slice(-3);
        await pane.shot(`${round}-reopened`);
        const saveStarted = Date.now();
        const after = await pane.save(`after-${round}.pdf`, 60_000).then(saved => read(saved.path), error => String(error).slice(0, 200));
        evidence.saveSeconds = (Date.now() - saveStarted) / 1000;
        if (typeof after === "string") evidence.saved = after;
        else {
          kept.push(`EARLIER ${round}`);
          evidence.saved = { earlier: kept.map(text => [text, after.text.includes(text)]), lastSecondEditSurvived: after.text.includes(`LAST ${round}`), attachments: after.attachments, pages: after.pages };
          verdicts.push({ step: `cancel, keep waiting, cancel, reopen, save (round ${round})`, pass: kept.every(text => after.text.includes(text)) && after.attachments === 0, evidence });
        }
      } catch (error) {
        evidence.error = String(error).slice(0, 400);
        await pane.shot(`${round}-failed`).catch(() => undefined);
      }
      if (!("saved" in evidence) || typeof evidence.saved === "string") verdicts.push({ step: `cancel, keep waiting, cancel, reopen, save (round ${round})`, pass: false, evidence });
      console.log(`TIMING round-${round} ${JSON.stringify(evidence)}`);
    }
  } finally {
    console.log(`TIMING console ${JSON.stringify(lines.filter(line => !line.includes("Canvas2D")).slice(0, 30))}`);
    await pane.context.close();
  }
}

await runSteps(["rounds"], { rounds });
