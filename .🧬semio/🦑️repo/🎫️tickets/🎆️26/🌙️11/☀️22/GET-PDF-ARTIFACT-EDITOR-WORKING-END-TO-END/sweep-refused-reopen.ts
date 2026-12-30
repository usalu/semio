import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { fixtures, out, runSteps, session, verdicts } from "./journey-kit.ts";

/** 🛟️ What a refused 6 MB merge does to the open document, twice: the notices, whether the editor reopens and when input and Save work again, whether the edit before survived, and every console line with its time.
 * Usage: `PDF_PANE_URL=<static site> sh run-one.sh <name> sweep-refused-reopen`, after `sweep-large-edits.ts` built the fixtures.
 * @see ./WAVE-4/merge/REPORT.md */
const base = join(fixtures, "batch2", "tools.pdf");
const big = join(fixtures, "large-edit", "merge-5mb.pdf");
const read = "import sys,pymupdf;d=pymupdf.open(sys.argv[1]);t=''.join(p.get_text() for p in d);print(d.page_count,*[w for w in ('SMALLEDIT','AFTERONE','AFTERTWO') if w in t.replace(' ','').replace('\\n','')])";

async function reopen(browser: Browser) {
  const pane = await session(browser, "en-US", "refused-reopen");
  const page = pane.page, lines: string[] = [];
  const say = (text: string) => lines.push(`${new Date().toISOString()} ${text}`);
  page.on("console", message => { if (!/getImageData|typed-operation slots/u.test(message.text())) say(`console.${message.type()}: ${message.text()}`); });
  page.on("pageerror", error => say(`pageerror: ${error.stack ?? error.message}`));
  const notices = () => page.evaluate(() => [...((window as unknown as { __journeyNotices?: string[] }).__journeyNotices ?? [])]);
  const edit = async (text: string, row: number, seconds: number) => {
    const started = Date.now();
    for (; Date.now() - started < seconds * 1000; await page.waitForTimeout(2000)) {
      try {
        const before = JSON.stringify(await pane.canvasHash());
        await pane.act("insert-text", { page: "1", x: "100", y: String(row), text, height: "24" });
        for (let wait = 0; wait < 20; wait++, await page.waitForTimeout(500)) if (JSON.stringify(await pane.canvasHash()) !== before) return { ok: true, afterMs: Date.now() - started };
      } catch (error) { say(`driver: input failed: ${String(error).split("\n")[0]!.slice(0, 200)}`); }
    }
    return { ok: false, afterMs: Date.now() - started };
  };
  const save = async (name: string) => {
    try {
      const file = await pane.save(name, 180_000);
      const run = Bun.spawnSync([...python, "-c", read, join(out, name)], { stdout: "pipe", stderr: "pipe" });
      return { bytes: file.bytes.byteLength, pymupdf: `${run.stdout}${run.stderr}`.trim().slice(0, 200) };
    } catch (error) { return { bytes: 0, pymupdf: String(error).split("\n")[0]!.slice(0, 200) }; }
  };
  const evidence: Record<string, unknown> = {};
  try {
    await pane.open(base, 300_000);
    await page.waitForTimeout(5000);
    evidence.smallEdit = await edit("SMALL EDIT", 700, 60);
    await page.waitForTimeout(12_000);
    for (const [round, word, row] of [["one", "AFTER ONE", 660], ["two", "AFTER TWO", 620]] as const) {
      const seen = (await notices()).length, started = Date.now();
      say(`driver: merge ${round} starts`);
      try {
        const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60_000 }), pane.act("merge-pick", { page: "5", extra: "" })]);
        await chooser.setFiles(big);
        say(`driver: merge ${round} file chosen`);
      } catch (error) { say(`driver: merge ${round} could not start: ${String(error).split("\n")[0]!.slice(0, 200)}`); }
      let refusedMs: number | null = null, reopenedMs: number | null = null;
      for (; Date.now() - started < 90_000 && reopenedMs === null; await page.waitForTimeout(500)) {
        const fresh = (await notices()).slice(seen);
        if (refusedMs === null && fresh.length > 0) refusedMs = Date.now() - started;
        if (fresh.some(line => /reopened from the saved document/iu.test(line))) reopenedMs = Date.now() - started;
      }
      await page.screenshot({ path: join(out, `refused-${round}.png`) });
      say(`driver: merge ${round} first input after refusal starts`);
      const input = await edit(word, row, 90);
      say(`driver: merge ${round} input ${input.ok ? "painted" : "failed"}`);
      evidence[round] = { refusedMs, reopenedMs, input, notices: (await notices()).slice(seen), save: await save(`after-${round}.pdf`) };
      await page.screenshot({ path: join(out, `after-${round}.png`) });
      await page.waitForTimeout(8000);
    }
  } finally {
    await Bun.write(join(out, "console-timed.log"), `${lines.join("\n")}\n`);
    console.log(`REOPEN ${JSON.stringify(evidence)}`);
    verdicts.push({ step: "a refused merge leaves the editor usable twice", pass: ["one", "two"].every(round => { const at = evidence[round] as { input?: { ok: boolean }; save?: { bytes: number } } | undefined; return !!at?.input?.ok && !!at.save?.bytes; }), evidence });
    await pane.context.close();
  }
}

await runSteps(["reopen"], { reopen });
