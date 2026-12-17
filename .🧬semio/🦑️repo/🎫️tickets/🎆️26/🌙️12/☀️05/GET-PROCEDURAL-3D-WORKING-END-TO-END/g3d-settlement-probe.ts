/** 🔬️ Observe a selected example and existing runtime signals. */
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const [pattern = "Mesh Workbench|Netzwerkstatt", duration = "60", expected = "7", language = "en"] = process.argv.slice(2);
const seconds = Number(duration), expectedNodes = Number(expected);
if (!Number.isFinite(seconds) || seconds <= 0 || !Number.isInteger(expectedNodes) || expectedNodes <= 0) throw new Error("Invalid duration or expected node count");
const origin = process.env.SEMIO_TEST_SERVICE_ORIGIN;
if (!origin) throw new Error("SEMIO_TEST_SERVICE_ORIGIN is required");
const browser = await launchBrowserV1();
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: language });
if (process.env.G3D_DIAG === "1") await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
const page = await context.newPage();
const counts = { tick: 0, resolve: 0, tessellate: 0, guestTurns: 0, guestMicros: 0, silent: 0, invocationSignals: 0 };
const observe = (message: { text(): string }) => {
  const text = message.text();
  const guest = /guest linear memory turn=\d+ .*elapsed_us=(\d+)/.exec(text);
  if (guest) { counts.guestTurns++; counts.guestMicros += Number(guest[1]); }
  if (/typed-operation silent/.test(text)) counts.silent++;
  if (!/performInvocation settled/.test(text)) return;
  counts.invocationSignals++;
  const action = /"actionId"\s*:\s*"([^"]+)/.exec(text)?.[1];
  if (action?.endsWith("flowEvalTick")) counts.tick++;
  else if (action?.endsWith("flowEvalResolve")) counts.resolve++;
  else if (action?.endsWith("flowTessellateResolve")) counts.tessellate++;
};
page.on("console", observe);
page.on("worker", worker => worker.on("console", observe));
try {
  await page.goto(origin);
  await page.waitForSelector('[id="framework.panel.artifact"]', { timeout: 120000 });
  await page.waitForTimeout(5000);
  const skip = page.locator('[id="ui.introduction.skip"]');
  if (await skip.count()) await skip.click().catch(() => {});
  const picker = page.locator('[id="playground.navbar.fixture"]');
  const previousFixture = (await picker.innerText()).trim();
  await picker.click();
  const option = page.locator('[role="option"]').filter({ hasText: new RegExp(pattern, "i") }).first();
  const example = (await option.innerText()).trim();
  if (previousFixture === example) throw new Error(`The app already opened ${example} before measurement`);
  const initial = { ...counts }, started = Date.now();
  await option.click();
  await picker.getByText(example, { exact: true }).waitFor({ timeout: seconds * 1000 });
  const artifact = page.locator('[id="framework.panel.artifact"]');
  if (await artifact.getAttribute("aria-pressed") !== "true") await artifact.click();
  let previous = "", settledAt: number | null = null, final: string[] = [];
  while (Date.now() - started < seconds * 1000) {
    final = (await page.locator('[role="treeitem"]').allInnerTexts()).map(s => s.replace(/\s+/g, " ").trim()).filter(s => /Evaluated|Queued|Computing|Blocked|Error|Ausgewertet|Warteschlange|Berechnung|Blockiert|Fehler/.test(s));
    const elapsedMs = Date.now() - started, state = JSON.stringify(final);
    if (state !== previous) { console.log(JSON.stringify({ event: "nodes", elapsedMs, nodes: final })); previous = state; }
    const evaluated = final.filter(s => /Evaluated|Ausgewertet/.test(s)).length;
    if (evaluated === expectedNodes && final.length === expectedNodes) { settledAt = elapsedMs; break; }
    await page.waitForTimeout(250);
  }
  const delta = Object.fromEntries(Object.entries(counts).map(([key, value]) => [key, value - initial[key as keyof typeof initial]]));
  console.log(JSON.stringify({ event: "result", origin, pattern, expectedNodes, settledAtMs: settledAt, elapsedMs: Date.now() - started, nodes: final, counts: delta, countsObserved: delta.invocationSignals > 0, diagnosticsEnabled: process.env.G3D_DIAG === "1" }));
} finally { await browser.close(); }
