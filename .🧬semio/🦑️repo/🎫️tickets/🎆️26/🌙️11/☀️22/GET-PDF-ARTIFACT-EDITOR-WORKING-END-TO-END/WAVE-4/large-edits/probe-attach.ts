import type { Browser } from "playwright";
import { join } from "node:path";
import { fixtures, runSteps, session, uiControl, verdicts, out } from "../../journey-kit.ts";

/** 🔬️ Attaches files of growing size (KiB, argv) and records when each appears, what the stall band reports while it waits, and every console line.
 * Usage: `PDF_PANE_URL=<site> sh run-one.sh attach-probe WAVE-4/large-edits/probe-attach [KiB ...]` */
const sizes = process.argv.slice(2).length > 0 ? process.argv.slice(2) : ["0", "40", "48", "49", "64", "128", "256", "1024"];
const bound = Number(process.env.ATTACH_BOUND_MS ?? 150_000);
const cancelAt = Number(process.env.ATTACH_CANCEL_AT_S ?? 100);

async function attach(browser: Browser, kib: string) {
  const pane = await session(browser, "en-US", `attach-${kib}`);
  const lines: string[] = [];
  let started = 0;
  pane.page.on("console", message => {
    if (started === 0) return;
    lines.push(`+${((Date.now() - started) / 1000).toFixed(1)} ${message.type()} ${message.text().slice(0, 400)}`);
  });
  const file = join(out, `attachment-${kib}k.bin`);
  const bytes = new Uint8Array(Number(kib) * 1024);
  for (let at = 0, seed = 1; at < bytes.length; at++) bytes[at] = (seed = (seed * 48271) % 2147483647) & 255;
  await Bun.write(file, bytes);
  const samples: string[] = [];
  let appeared: number | null = null;
  try {
    const opened = await pane.open(join(fixtures, "batch2", "tools.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.page.waitForTimeout(3000);
    if (kib === "0") {
      appeared = 0;
      samples.push(await pane.save("control.pdf", 60_000).then(saved => `control save without an attachment ${saved.bytes.byteLength} bytes`, error => `control save failed: ${String(error).slice(0, 200)}`));
      return;
    }
    await pane.showTab("pdf.attachments");
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), uiControl(pane.page, "pdf-attachments-add").then(control => control.click())]);
    started = Date.now();
    await chooser.setFiles(file);
    let sampled = 0, pictured = false, cancelled = false;
    while (Date.now() - started < bound) {
      const state = await pane.page.evaluate(name => ({
        listed: (document.querySelector('[id="pdf.attachments"]') as HTMLElement | null)?.innerText.includes(name) ?? false,
        band: Array.from(document.querySelectorAll("[data-semio-command-stall-id]")).map(row => `${(row as HTMLElement).innerText.replaceAll("\n", " ")} [${row.querySelector("progress")?.getAttribute("title") ?? ""}]`).join(" || "),
        notices: Array.from(document.querySelectorAll("[data-semio-transient-notice]")).map(node => (node as HTMLElement).innerText).join(" || "),
      }), `attachment-${kib}k`);
      const seconds = (Date.now() - started) / 1000;
      if (seconds >= sampled) { samples.push(`+${seconds.toFixed(1)} band=${state.band} notices=${state.notices}`); sampled += 5; }
      if (!pictured && seconds >= 10) { pictured = true; await pane.shot(`attach-${kib}k-10s`); samples.push(`+${seconds.toFixed(1)} screenshot band=${state.band}`); }
      if (state.listed) { appeared = seconds; break; }
      if (!cancelled && state.band !== "" && seconds >= cancelAt) {
        cancelled = true;
        await pane.page.locator("[data-semio-command-stall-cancel]").first().click();
        await pane.page.waitForTimeout(5000);
        samples.push(`+${seconds.toFixed(1)} cancelled, 5 s later bands=${await pane.page.locator("[data-semio-command-stall-id]").count()} notices=${(await pane.notices()).slice(-2).join(" || ")}`);
        break;
      }
      if (state.notices.includes("could not")) { samples.push(`+${seconds.toFixed(1)} notices=${state.notices}`); break; }
      await pane.page.waitForTimeout(250);
    }
    await pane.shot(`attach-${kib}k`);
    const saveStarted = Date.now();
    samples.push(await pane.save(`after-${kib}k.pdf`, 60_000).then(saved => `save ${saved.bytes.byteLength} bytes in ${(Date.now() - saveStarted) / 1000} s`, error => `save failed: ${String(error).slice(0, 200)}`));
  } catch (error) {
    samples.push(`error ${String(error).slice(0, 300)}`);
  } finally {
    await Bun.write(join(out, `console-${kib}k.log`), `${lines.join("\n")}\n`);
    console.log(`TIMING attach-${kib}k ${JSON.stringify({ appearedSeconds: appeared, consoleLines: lines.length, samples, notices: await pane.notices().catch(() => []) })}`);
    verdicts.push({ step: `attach ${kib} KiB appears within ${bound / 1000} s`, pass: appeared !== null, evidence: { appeared, samples } });
    await pane.context.close();
  }
}

await runSteps(sizes, Object.fromEntries(sizes.map(kib => [kib, (browser: Browser) => attach(browser, kib)])));
