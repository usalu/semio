import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, fixtures, reload, runSteps, session, verdicts } from "./journey-kit.ts";

/** 🧬️ What a reload keeps of a stored document: the file saved before the reload and the one saved after it are compared by pypdf (title and other information, XMP, page order and rotation, text, annotations, form values, attachments, outline, labels, encryption), with what the Title field shows and whether undo still works.
 * Usage: `PDF_PANE_URL=<static site> PDF_JOURNEY_OUT=<name> repo <this file> [new-<en|de> rich-<en|de> locked-<en|de>]` from the repo root.
 * @see ./fidelity-oracle.py */
type Language = "en" | "de";
type Pane = Awaited<ReturnType<typeof session>>;
const folder = join(fixtures, "fidelity");
const python_ = (...args: string[]) => Bun.spawnSync([...python, join(import.meta.dir, "fidelity-oracle.py"), ...args], { stdout: "pipe", stderr: "pipe" });
if (python_("fixtures", folder).exitCode !== 0) throw new Error("fixtures failed");
const verdict = (language: Language, step: string, pass: boolean, evidence: Record<string, unknown>) => verdicts.push({ step: `${language}: ${step}`, pass, evidence });
const locale = (language: Language) => language === "en" ? "en-US" as const : "de-DE" as const;
type Dump = Record<string, unknown>;

async function dumped(pane: Pane, name: string, password = ""): Promise<{ dump: Dump | null; error: string }> {
  const file = await pane.save(name).then(saved => ({ path: saved.path, error: "" }), error => ({ path: "", error: String(error).slice(0, 300) }));
  if (!file.path) return { dump: null, error: file.error };
  const run = python_("dump", file.path, password);
  return run.exitCode === 0 ? { dump: JSON.parse(run.stdout.toString()) as Dump, error: "" } : { dump: null, error: run.stderr.toString().slice(-500) };
}
const differences = (before: Dump | null, after: Dump | null) => Object.keys(before ?? {}).filter(key => JSON.stringify(before![key]) !== JSON.stringify(after?.[key])).map(key => ({ key, before: before![key], after: after?.[key] }));

async function compare(pane: Pane, language: Language, name: string, password = "") {
  await pane.page.waitForTimeout(8000);
  const shownBefore = await pane.titleValue(language);
  const before = await dumped(pane, `${language}-${name}-before.pdf`, password);
  await pane.page.waitForTimeout(8000);
  await pane.shot(`${language}-${name}-before`);
  await reload(pane.page);
  await pane.page.waitForTimeout(5000);
  await pane.showTab("pdf.object");
  let shownAfter = await pane.titleValue(language);
  for (const deadline = Date.now() + 20_000; shownAfter !== shownBefore && Date.now() < deadline; shownAfter = await pane.titleValue(language)) await pane.page.waitForTimeout(1000);
  await pane.shot(`${language}-${name}-after`);
  const after = await dumped(pane, `${language}-${name}-after.pdf`, password);
  const lost = differences(before.dump, after.dump);
  verdict(language, `${name}: the file saved after a reload holds what the one saved before it held`, before.dump !== null && after.dump !== null && lost.length === 0, { lost, before: before.dump, errors: [before.error, after.error].filter(Boolean), notices: (await pane.notices()).slice(-4) });
  verdict(language, `${name}: the Title field shows the same after a reload`, shownAfter === shownBefore, { shownBefore, shownAfter, storedTitle: (after.dump?.info as Record<string, string> | undefined)?.["/Title"] });
  return after.dump;
}

async function withPane(browser: Browser, language: Language, step: string, work: (pane: Pane) => Promise<void>) {
  const pane = await session(browser, locale(language), `${step}-${language}`);
  try {
    await work(pane);
    consoleVerdict(`${language} ${step}`, pane);
  } finally { await pane.context.close(); }
}

const fresh = (browser: Browser, language: Language) => withPane(browser, language, "new", async pane => {
  await pane.page.waitForTimeout(3000);
  await pane.setTitle(language, "Kept Title");
  const done: Record<string, unknown> = {};
  const act = async (id: string, args: Record<string, string>) => { done[id] = await pane.act(id, args).then(result => result.submitted, error => String(error).slice(0, 120)); };
  await pane.showTab("pdf.object");
  await pane.insertText("First page text", "1");
  await act("insert-page", { page: "2", width: "595", height: "842" });
  await pane.insertText("Second page text", "2");
  await act("set-page-rotation", { page: "2", x: "90" });
  await act("move-page", { page: "2", x: "1" });
  await act("create-annotation", { page: "1", object: "note", text: "A kept note", x: "300", y: "500", width: "24", height: "24", red: "1", green: "0.8", blue: "0" });
  await compare(pane, language, "new");
  verdicts.at(-1)!.evidence.actions = done;
  const before = await dumped(pane, `${language}-new-undo-before.pdf`);
  let undone = before, presses = 0;
  while (presses < 12 && differences(before.dump, undone.dump).length === 0) {
    for (let index = 0; index < 4; index++, presses++) { await pane.press("undo").catch(() => undefined); await pane.page.waitForTimeout(2500); }
    undone = await dumped(pane, `${language}-new-undo-after.pdf`);
  }
  verdict(language, "undo still reverts the last edit after a reload", before.dump !== null && undone.dump !== null && differences(before.dump, undone.dump).length > 0, { presses, changedByUndo: differences(before.dump, undone.dump).map(row => row.key), notices: (await pane.notices()).slice(-4) });
});

const opened = (name: string, password?: string) => (browser: Browser, language: Language) => withPane(browser, language, name, async pane => {
  if (password === undefined) await pane.open(join(folder, "rich.pdf"));
  else {
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser"), pane.press("openArtifactFile")]);
    await chooser.setFiles(join(folder, "rich-locked.pdf"));
    const secret = pane.page.locator('input[name="secret"][type="password"]');
    await secret.waitFor({ state: "visible", timeout: 60_000 });
    await secret.fill(password);
    await secret.press("Enter");
    await secret.waitFor({ state: "hidden", timeout: 60_000 });
  }
  await pane.page.waitForTimeout(8000);
  await pane.showTab("pdf.object");
  await pane.insertText("Edit before reload", "1");
  await compare(pane, language, name, password ?? "");
});

const flows: Record<string, (browser: Browser, language: Language) => Promise<void>> = { new: fresh, rich: opened("rich"), locked: opened("locked", "Zq7-Kestrel-9913") };
const steps = Object.fromEntries((["en", "de"] as const).flatMap(language => Object.entries(flows).map(([name, flow]) => [`${name}-${language}`, (browser: Browser) => flow(browser, language)])));
await runSteps(Object.keys(steps), steps);
