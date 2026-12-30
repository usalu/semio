import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, out, runSteps, session, verdicts } from "./journey-kit.ts";
import fixture from "./hebrew-fixture.json" with { type: "json" };

/** 🔤️ Opens a blank PDF, inserts Hebrew, saves, reopens and independently inspects both saved copies. */
async function journey(browser: Browser, language: "en" | "de") {
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", `hebrew-${language}`);
  const oracle = (mode: string, path: string) => {
    const result = Bun.spawnSync([...python, join(import.meta.dir, "hebrew-oracle.py"), mode, path], { stdout: "pipe", stderr: "pipe" });
    return { ok: result.exitCode === 0, output: `${result.stdout}${result.stderr}` };
  };
  try {
    const blank = join(out, `${language}-blank.pdf`);
    const made = oracle("fixture", blank);
    if (!made.ok) throw new Error(made.output);
    const opened = await pane.open(blank);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.showTab("pdf.object");
    await pane.insertText(fixture.text, "1");
    const first = await pane.save(`${language}-hebrew.pdf`, 180_000);
    const firstCheck = oracle("check", first.path);
    const reopened = await pane.open(first.path);
    if (!reopened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(reopened.notice);
    const second = await pane.save(`${language}-hebrew-reopened.pdf`, 180_000);
    const secondCheck = oracle("check", second.path);
    verdicts.push({ step: `${language}: Hebrew insertion survives save and reopen`, pass: firstCheck.ok && secondCheck.ok, evidence: { first: firstCheck.output, reopened: secondCheck.output } });
    consoleVerdict(`${language} Hebrew`, pane);
  } finally { await pane.context.close(); }
}

const steps = { "hebrew-en": (browser: Browser) => journey(browser, "en"), "hebrew-de": (browser: Browser) => journey(browser, "de") };
await runSteps(Object.keys(steps), steps);
