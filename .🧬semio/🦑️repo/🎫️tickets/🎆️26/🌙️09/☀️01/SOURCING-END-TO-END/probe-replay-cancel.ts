import { assert, awaitBeacon, dismissIntroduction, runJourneys, session, url, type Browser } from "./journey-kit.ts";

/** 🔁️ Probe (6081): cancel the history-edit replay several times, replay again, and require the curated table to show the edited count while the replay reads "Ready to finalize" (before any finalize), with no actor fault.
 * Usage: `JOURNEY=replay-cancel bun probe-replay-cancel.ts [en|de ...]` with the native sourcing host answering on 6081. Does not edit journey files.
 * @see ./time-travel-replay-fixes-2026-11-28.md */

const historyPrefix = "panel:framework.panel.history/";
const FAULT = /zero-progress|native-return-refused|exceeds its caller grant|original-turn\./u;

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, curated, rowIn, countIn, names, settle, eventually, pool, t } = s;
  const kvh = language === "en" ? "KVH C24 100×200" : "Konstruktionsvollholz C24 100×200";
  const edit = language === "en" ? "Edit" : "Bearbeiten";
  const control = (id: string) => page.locator(`[id='${id}']`);
  const fault = page.locator(`[id='${historyPrefix}framework.history.timeTravel.fault']`);
  const inputs = () => page.locator(`[id*='/framework.history.editor.input.']:not([id$='.row']) input, input[id*='/framework.history.editor.input.']`);
  const arm = () => page.evaluate(() => {
    const host = window as unknown as { __cancel?: { clicked: boolean; observer: MutationObserver } };
    host.__cancel?.observer.disconnect();
    const state = { clicked: false, observer: new MutationObserver(() => { const button = document.getElementById("shell.time-travel.cancel-replay"); if (button && !state.clicked) { state.clicked = true; button.click(); } }) };
    state.observer.observe(document.body, { subtree: true, childList: true, attributes: true });
    host.__cancel = state;
  });
  const disarm = () => page.evaluate(() => (window as unknown as { __cancel?: { observer: MutationObserver } }).__cancel?.observer.disconnect());
  const clicked = () => page.evaluate(() => (window as unknown as { __cancel: { clicked: boolean } }).__cancel.clicked);
  await page.goto(url);
  assert.match((await awaitBeacon(page, Date.now() + 300_000)) ?? "", /^ready/u);
  await dismissIntroduction(page);
  await settle(3000);
  await page.locator("[id='framework.panel.history']").click();
  await rowIn(pool(), kvh).getByRole("button", { name: t.increase, exact: true }).click();
  await eventually(async () => assert.ok((await names(curated())).includes(kvh), "kvh not curated"));
  const entry = page.locator(`[id^='${historyPrefix}framework.history.commands␟'],[id^='${historyPrefix}framework.history.entry.']`).filter({ hasText: /beam-kvh-c24/u }).first();
  const row = page.locator(`[id^='${historyPrefix}framework.history.mutation.']`).filter({ hasText: "beam-kvh-c24" }).first();
  if (!(await row.isVisible().catch(() => false))) await entry.locator("button").first().click();
  await eventually(async () => assert.ok(await row.isVisible(), "mutation row not shown"));
  await row.getByRole("button", { name: edit, exact: true }).click();
  await eventually(async () => assert.ok(await inputs().count() > 0, "no editor input"), 12_000);
  await inputs().first().fill("3");
  const rerun = control("shell.time-travel.rerun"), finalize = control("shell.time-travel.finalize");
  const evidence: Record<string, unknown> = { cancels: 0 };
  await arm();
  await control("ui.timeTravel.accept").click();
  for (let cycle = 0; cycle < 4; cycle++) {
    await eventually(async () => assert.ok(await clicked() || await finalize.isEnabled(), "the replay neither offered Cancel replay nor finished"), 60_000);
    if (!(await clicked())) break;
    await eventually(async () => assert.ok(await fault.count() > 0 || (await control("shell.time-travel.cancel-replay").count() === 0 && await finalize.isEnabled()), "the cancel never settled"), 90_000);
    if (await fault.count() === 0) break;
    evidence.cancels = Number(evidence.cancels) + 1;
    await eventually(async () => assert.ok(await rerun.isEnabled(), "Replay again is not offered after the cancel"));
    if (cycle < 3) await arm(); else await disarm();
    await rerun.click();
  }
  await disarm();
  await eventually(async () => assert.ok(await control("shell.time-travel.cancel-replay").count() === 0 && await finalize.isEnabled(), "the last replay never finished"), 120_000);
  evidence.countWhileReady = await countIn(curated(), kvh).inputValue();
  assert.equal(evidence.countWhileReady, "3", "the curated table shows the unedited count although the replay is ready to finalize");
  assert.ok(Number(evidence.cancels) >= 1, "no cancel landed; nothing was probed");
  await control("ui.timeTravel.exit").click();
  await eventually(async () => assert.equal(await countIn(curated(), kvh).inputValue(), "1", "exit kept the unfinalized edit"));
  const bad = s.faults.filter(line => FAULT.test(line));
  assert.deepEqual(bad, [], `actor faults: ${bad.join(" | ")}`);
  console.log(`PROBE ${language}: ${JSON.stringify(evidence)}`);
  await s.context.close();
}

await runJourneys("replay-cancel", journey);
