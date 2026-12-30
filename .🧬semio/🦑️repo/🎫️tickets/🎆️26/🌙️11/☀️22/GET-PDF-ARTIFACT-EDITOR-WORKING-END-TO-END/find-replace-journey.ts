import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, out, reveal, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

const spec = await Bun.file(join(import.meta.dir, "find-replace.cases.json")).json();
const source = join(out, "find-replace-input.pdf");
function check(mode: string, path: string) {
  const run = Bun.spawnSync([...python, join(import.meta.dir, "find-replace-oracle.py"), mode, path], { stdout: "pipe", stderr: "pipe" });
  if (run.exitCode !== 0) throw new Error(run.stderr.toString().slice(-1600));
  return JSON.parse(run.stdout.toString());
}
const fixture = check("fixture", source);

async function run(browser: Browser, language: "en" | "de") {
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", `find-replace-${language}`);
  const label = spec.labels[language];
  const evidence: Record<string, unknown> = { fixture, phase: "open" };
  const report = (stage: string) => { evidence.phase = stage; };
  const assertOpen = async (path: string) => {
    const opened = await pane.open(path, 90_000);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
  };
  const find = 'input[data-ui-node-key="pdf-view-find"]:visible';
  const matches = '[data-ui-node-key="pdf-view-matches"]';
  const controls = pane.page.locator('[id="pdf.view"]:visible');
  const status = async (expected: string | string[]) => {
    const wanted = typeof expected === "string" ? [expected] : expected;
    await pane.page.waitForFunction(({ matches, wanted }) => {
      const shown = [...document.querySelectorAll(`[id="pdf.view"] ${matches}`)].filter(node => node.getClientRects().length > 0);
      return shown.length === 1 && wanted.includes((shown[0]?.textContent ?? "").trim());
    }, { matches, wanted }, { timeout: 20_000 });
    return (await controls.locator(matches + ":visible").textContent())?.trim();
  };
  const navigate = async (suffix: "next" | "previous", expected: string) => {
    await (await uiControl(controls, `pdf-view-find-${suffix}`)).click();
    return status(expected);
  };
  try {
    await assertOpen(source);
    report("find controls");
    await pane.showTab("pdf.view");
    if (!await controls.locator(find).count()) {
      const section = '[data-slot="tree-section-row"]';
      if (!await reveal(pane.page, "pdf.view", section)) throw new Error("View section is missing");
      const heading = controls.locator(section).filter({ hasText: new RegExp(`^${label.family}$`, "u") });
      if (await heading.getAttribute("data-state") === "closed") await heading.click();
    }
    const query = controls.locator(find);
    await query.fill(spec.query);
    evidence.initialMatches = await status(label.allMatches);
    evidence.live = await controls.locator(matches + ":visible").evaluate(node => node.getAttribute("aria-live") ?? node.closest("[aria-live]")?.getAttribute("aria-live"));
    if (evidence.live !== "polite") throw new Error("Match status is not a polite live region");
    report("match case and navigation");
    await (await uiControl(controls, "pdf-view-match-case")).click();
    evidence.caseMatches = await status(label.caseMatches);
    evidence.navigation = [await navigate("next", label.first), await navigate("next", label.second), await navigate("previous", label.first), await navigate("next", label.second)];
    report("replace one");
    await controls.locator('input[data-ui-node-key="pdf-view-replacement"]:visible').fill(spec.replacement);
    await (await uiControl(controls, "pdf-view-replace")).click();
    evidence.remaining = await status(label.remaining);
    const single = await pane.save(`${language}-replace-one.pdf`);
    evidence.single = check("single", single.path);

    report("replace all");
    await (await uiControl(controls, "pdf-view-replace-all")).click();
    evidence.afterAll = await status(label.none);
    const all = await pane.save(`${language}-replace-all.pdf`);
    evidence.all = check("all", all.path);

    report("reopen");
    await assertOpen(all.path);
    const reopened = await pane.save(`${language}-replace-all-reopened.pdf`);
    evidence.reopened = check("all", reopened.path);
    report("complete");
    verdicts.push({ step: `${language}: Find navigation, case sensitivity, Replace and Replace All survive export and reopen`, pass: true, evidence });
  } catch (error) {
    evidence.error = String(error);
    evidence.visibleStatus = await controls.locator(matches + ":visible").allTextContents().catch(() => []);
    await pane.shot(`find-replace-${language}-failure`).catch(() => undefined);
    verdicts.push({ step: `${language}: Find navigation, case sensitivity, Replace and Replace All survive export and reopen`, pass: false, evidence });
  } finally {
    try { consoleVerdict(`${language} find and replace`, pane); } finally { await pane.context.close(); }
  }
}

await runSteps(["en", "de"], { en: browser => run(browser, "en"), de: browser => run(browser, "de") });
