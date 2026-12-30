import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, out, reveal, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";
import { windowPanel } from "./sweep-attachments-draft.ts";
import vectors from "./accessibility-field-journey-vectors.json";

type Language = "en" | "de";

async function accessibilityFields(browser: Browser, language: Language) {
  const panelName = language === "en" ? "Accessibility" : "Barrierefreiheit";
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", "accessibility-fields-" + language);
  const script = join(import.meta.dir, "accessibility-field-journey-oracle.py");
  const source = join(out, language + "-accessible-source.pdf");
  const evidence: Record<string, unknown> = {};
  const runOracle = (phase: string, file: string, variant: string) => {
    const run = Bun.spawnSync([...python, script, phase, file, variant], { stdout: "pipe", stderr: "pipe", timeout: 30000 });
    if (run.exitCode !== 0) throw new Error(run.stderr.toString().slice(-1800));
    return JSON.parse(run.stdout.toString());
  };
  const controls = {
    title: "pdf-accessibility-title",
    language: "pdf-accessibility-language",
    alt: "pdf-accessibility-figure-0-alternative",
  } as const;

  async function display() {
    const body = await windowPanel(pane, "pdf.accessibility", panelName);
    const instance = await body.getAttribute("id");
    if (!instance) throw new Error("Missing accessibility window identity");
    await reveal(pane.page, instance, '[data-ui-node-key="pdf-accessibility-figure-0-alternative"], [id$="/pdf-accessibility-figure-0-alternative"]');
    return instance;
  }

  let pass = false;
  try {
    evidence.source = runOracle("fixture", source, "source");
    const opened = await pane.open(source);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    evidence.window = await display();
    for (const [field, key] of Object.entries(controls) as [keyof typeof controls, string][]) {
      const control = await uiControl(pane.page, key);
      if (await control.inputValue() !== vectors.source[field]) throw new Error("Unexpected initial field " + field);
      await control.fill(vectors[language][field]);
      await control.press("Tab");
    }
    const saved = await pane.save(language + "-accessible-saved.pdf", 180000);
    if (!saved.bytes.byteLength) throw new Error("PDF save is empty");
    evidence.saved = runOracle("check", saved.path, language);
    const reopened = await pane.open(saved.path);
    if (!reopened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(reopened.notice);
    await display();
    for (const [field, key] of Object.entries(controls) as [keyof typeof controls, string][]) {
      const control = await uiControl(pane.page, key);
      if (await control.inputValue() !== vectors[language][field]) throw new Error("Reopened field differs: " + field);
    }
    evidence.reopened = true;
    pass = true;
  } catch (error) {
    evidence.error = String(error).slice(0, 1200);
  } finally {
    verdicts.push({ step: language + ": accessibility title, language and alternative text save and reopen", pass, evidence });
    try { consoleVerdict(language + " accessibility fields", pane); }
    finally { await pane.context.close(); }
  }
}

await runSteps(["en", "de"], {
  en: browser => accessibilityFields(browser, "en"),
  de: browser => accessibilityFields(browser, "de"),
});
