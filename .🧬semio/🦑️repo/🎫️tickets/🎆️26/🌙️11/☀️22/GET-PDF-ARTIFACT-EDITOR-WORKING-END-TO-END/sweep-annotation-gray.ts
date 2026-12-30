import { python } from "./command-python.ts";
import { out, runSteps, session, verdicts } from "./journey-kit.ts";
import { join } from "node:path";
import type { Browser } from "playwright";

const oracle = (mode: string, file: string) => {
  const child = Bun.spawnSync([...python, join(import.meta.dir, "annotation-gray-journey-oracle.py"), mode, file], {stdout:"pipe",stderr:"pipe",timeout:30_000});
  return {ok:child.exitCode===0, output:`${child.stdout.toString()}${child.stderr.toString()}`.slice(-1500)};
};
async function gray(browser: Browser, language: "en" | "de") {
  const pane = await session(browser, language === "de" ? "de-DE" : "en-US", `gray-${language}`);
  try {
    const source = join(out, `gray-${language}-source.pdf`), made = oracle("create", source);
    if (!made.ok) throw Error(`source fixture: ${made.output}`);
    const opened = await pane.open(source);
    if (!opened.notice.includes("file-opened")) throw Error(`source open: ${opened.notice}`);
    const row = pane.page.getByRole("button", {name: /^(Annotation|Anmerkung)\s*:\s*Gray witness$/u});
    await pane.inTab("pdf.text-layer", async () => { await row.first().waitFor({state:"visible",timeout:15_000}); if (await row.count() !== 1) throw Error(`ambiguous annotation rows: ${await row.count()}`); await row.click(); });
    const names = language === "de" ? ["Rot", "Grün", "Blau"] : ["Red", "Green", "Blue"];
    const inputs = names.map(name => pane.page.locator('[id*="pdf.object"] input').and(pane.page.getByLabel(name,{exact:true})));
    for (const input of inputs) { await input.waitFor({state:"visible",timeout:12_000}); if (await input.count() !== 1) throw Error("ambiguous color input"); }
    const before = await Promise.all(inputs.map(input=>input.inputValue()));
    const correct = before.every(value => Math.abs(Number(value)-0.5)<1e-6);
    verdicts.push({step:`${language}: grayscale color channels`,pass:correct,evidence:{before}});
    if (!correct) return;
    await inputs[1].fill("0.6"); await inputs[1].press("Enter");
    await pane.page.waitForTimeout(1500);
    const saved = await pane.save(`gray-${language}-edited.pdf`), checked = oracle("check",saved.path);
    verdicts.push({step:`${language}: edited gray annotation saved`,pass:checked.ok && pane.faults.length===0,evidence:{oracle:checked.output,faults:pane.faults.slice(0,6)}});
    if (!checked.ok) return;
    const reopened = await pane.open(saved.path);
    if (!reopened.notice.includes("file-opened")) throw Error(`reopen failed: ${reopened.notice}`);
    const resaved = await pane.save(`gray-${language}-reopened.pdf`), rechecked = oracle("check",resaved.path);
    verdicts.push({step:`${language}: reopened gray annotation saved`,pass:rechecked.ok && pane.faults.length===0,evidence:{oracle:rechecked.output,faults:pane.faults.slice(0,6)}});
  } finally { await pane.context.close(); }
}
await runSteps(["en","de"], {en:browser=>gray(browser,"en"),de:browser=>gray(browser,"de")});
