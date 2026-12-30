import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, fixtures, out, reveal, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

/** 🖼️ Extracts source JPEGs through the mounted UI and verifies the download against two independent PDF readers. */
async function extraction(browser: Browser, language: "en" | "de") {
  const folder = join(fixtures, "image-extraction", language);
  const script = join(import.meta.dir, "image-export-neutral.py");
  const invoke = (...args: string[]) => {
    const result = Bun.spawnSync([...python, script, ...args], { stdout: "pipe", stderr: "pipe" });
    return { ok: result.exitCode === 0, output: (result.stdout.toString() + result.stderr.toString()).slice(-2000) };
  };
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", "image-extraction-" + language);
  const evidence = { locale: language, fixtureVerified: false, opened: false, buttonVisible: false, downloaded: false, name: "", oraclePass: false, oracleOutput: "", phase: "fixture", error: "" };
  try {
    const fixture = invoke("fixture", folder);
    evidence.fixtureVerified = fixture.ok && fixture.output.includes("two independent readers agree");
    if (!evidence.fixtureVerified) throw new Error("fixture oracle failed: " + fixture.output);
    evidence.phase = "open";
    const opened = await pane.open(join(folder, "image-export.pdf"));
    evidence.opened = opened.notice.startsWith("shell.documentTransfer.file-opened|");
    if (!evidence.opened) throw new Error("document open not confirmed: " + opened.notice);
    await pane.showTab("pdf.object");
    evidence.phase = "control";
    if (!await reveal(pane.page, "pdf.object", '[id$="/pdf-export-images"], [data-ui-node-key="pdf-export-images"]')) throw new Error("image export control not revealed");
    const control = await uiControl(pane.page, "pdf-export-images");
    evidence.buttonVisible = await control.isVisible();
    if (!evidence.buttonVisible) throw new Error("image export control not visible");
    evidence.phase = "download";
    const [download] = await Promise.all([pane.page.waitForEvent("download", { timeout: 90_000 }), control.click()]);
    evidence.downloaded = true;
    evidence.name = download.suggestedFilename();
    const path = join(out, language + "-images.zip");
    await download.saveAs(path);
    evidence.phase = "oracle";
    const checked = invoke("zip", folder, path);
    evidence.oraclePass = checked.ok && checked.output.includes("both independently extracted PDF images preserved and decoded");
    evidence.oracleOutput = checked.output;
    evidence.phase = "complete";
  } catch (error) {
    evidence.error = String(error).slice(0, 1000);
  } finally {
    const expected = language === "en" ? "images.zip" : "bilder.zip";
    const pass = evidence.fixtureVerified && evidence.opened && evidence.buttonVisible && evidence.downloaded && evidence.name === expected && evidence.oraclePass && evidence.phase === "complete" && evidence.error === "";
    verdicts.push({ step: language + ": mounted image extraction preserves both source images", pass, evidence });
    try { consoleVerdict(language + " image extraction", pane); }
    finally { await pane.context.close(); }
  }
}

await runSteps(["en", "de"], { en: browser => extraction(browser, "en"), de: browser => extraction(browser, "de") });
