import { clickUncovered, out, runSteps, session, verdicts } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { Browser } from "playwright";

/** 🔬️ Probe: the Command surface and the history Edit form of the current DOM, dumped as ids and texts to re-derive the `shell` and `history-replay` selectors. */
async function dump(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-shell");
  const { raiseHistory } = await import(join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts"));
  const result: Record<string, unknown> = {};
  try {
    await pane.setTitle("en", "Probe Title");
    for (let index = 1; index <= 4; index++) await pane.insertText(`Downstream Replay Witness ${index}`);
    await clickUncovered(pane.page, `[id="framework.category.command"]`);
    result.commandText = (await pane.page.evaluate(() => document.body.innerText)).slice(0, 1500);
    await pane.page.waitForTimeout(2500);
    result.layout = await pane.page.evaluate(() => [...document.querySelectorAll("[id]")].filter(element => /layout/iu.test(`${element.id} ${element.textContent?.slice(0, 80)}`) && element.children.length < 6).slice(0, 25).map(element => `${element.tagName} ${element.id.slice(-90)} | ${(element.textContent ?? "").trim().slice(0, 60)}`));
    result.commandRows = await pane.page.evaluate(() => [...document.querySelectorAll('[id^="command."]')].filter(element => !element.id.includes(".arg.")).slice(0, 40).map(element => `${element.id.slice(-80)} | ${(element.textContent ?? "").trim().slice(0, 40)}`));
    await raiseHistory(pane.page);
    await pane.page.waitForTimeout(2000);
    const entry = pane.page.locator(`[id*="framework.history.entry."]`).filter({ hasText: /Set document info|Dokumentinfo/u }).first();
    await entry.locator("button").first().click({ timeout: 20_000 });
    const mutation = pane.page.locator(`[id*="framework.history.mutation."]`).filter({ hasText: /Set document info|Dokumentinfo/u }).first();
    await mutation.getByRole("button", { name: /^(Edit|Bearbeiten)$/u }).click({ timeout: 20_000 });
    await pane.page.waitForTimeout(1500);
    result.mutations = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.mutation."]')].map(element => `${element.id.slice(-80)} | ${(element.textContent ?? "").trim().slice(0, 60)}`));
    await pane.page.waitForTimeout(10000);
    result.editorAfter10s = await pane.page.locator('[id*="framework.history.editor"]').count();
    result.band = await pane.page.evaluate(() => document.querySelector("[data-semio-time-travel]")?.outerHTML.slice(0, 1500));
    result.historyIds = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history"],[id*="framework.panel.history"]')].map(element => element.id.slice(-70)));
    result.scrolled = await pane.page.evaluate(async () => { const panel = document.querySelector('[id*="framework.panel.history"]'); const out: string[] = []; for (let node = panel as HTMLElement | null; node; node = node.parentElement) if (node.scrollHeight > node.clientHeight + 4) { out.push(`${node.tagName}#${node.id.slice(-50)} ${node.scrollHeight}/${node.clientHeight}`); node.scrollTop = node.scrollHeight; } await new Promise(done => setTimeout(done, 1500)); return { out, editor: document.querySelectorAll('[id*="framework.history.editor.input.info.title"]').length }; });
    result.history = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history"]')].filter(element => /editor|input|title/iu.test(element.id)).slice(0, 40).map(element => `${element.tagName} ${element.id.slice(-110)} | ${(element as HTMLInputElement).value ?? ""}`));
    await pane.shot("probe-shell-history");
    await writeFile(join(out, "probe-shell.json"), JSON.stringify(result, null, 1));
    verdicts.push({ step: "probe-shell", pass: true, evidence: result });
  } catch (error) { await writeFile(join(out, "probe-shell.json"), JSON.stringify({ ...result, error: String(error) }, null, 1)); throw error; } finally { await pane.context.close(); }
}
await runSteps(["dump"], { dump });
