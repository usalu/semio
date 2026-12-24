/** 👣️ Runs a browser scenario made of steps that build on each other. */
import { join } from "node:path";
import type { Driver } from "./bim-editor-driver.ts";
import { countDifferences, expectedCounts, type Counts, type Options, type StepResult } from "./bim-model-from-scratch-plan.ts";

export type Step = readonly [string, () => Promise<void>];

/** 🏃️ Runs the steps one after the other, always the first one; a failed one is told, its evidence kept, and the next one starts. */
export async function runSteps(driver: Driver, steps: (model: () => Counts) => readonly Step[], adds: Readonly<Record<string, Counts>>, options: Pick<Options, "steps">, pageErrors: string[] = [], evidence?: (step: string, findings: readonly string[]) => Promise<unknown>, log: (line: string) => void = console.log): Promise<{ results: StepResult[]; model: Counts }> {
  const results: StepResult[] = [];
  let model: Counts = {};
  const [first] = steps(() => model)[0]!;
  for (const [name, run] of steps(() => model)) {
    if (options.steps && !options.steps.includes(name) && name !== first) continue;
    driver.begin();
    const started = Date.now();
    let broken = false;
    try {
      await run();
      const added = adds[name];
      if (added) {
        const found = await driver.counts();
        driver.notes.push(...countDifferences(expectedCounts(model, added), found, Object.keys(added)));
        broken = countDifferences(expectedCounts(model, added), found, Object.keys(added)).length > 0;
        model = found;
      }
    } catch (error) {
      broken = true;
      driver.note(error instanceof Error ? error.message.split("\n")[0]! : String(error));
      await driver.idle().catch(() => undefined);
      model = await driver.counts().catch(() => model);
    }
    driver.notes.push(...pageErrors.splice(0).map((message) => `page error: ${message}`));
    const id = `${String(results.length + 1).padStart(2, "0")}-${name}`, findings = [...driver.notes], passed = !broken && findings.length === 0;
    const screenshot = await driver.page.screenshot({ path: join(driver.out, `${id}.png`) }).then(() => `${id}.png`, () => null);
    if (!passed) await evidence?.(id, findings);
    results.push({ step: name, ...driver.effort, ms: Date.now() - started, passed, screenshot, findings });
    log(`${passed ? "ok    " : "FAILED"} ${name.padEnd(14)} clicks=${driver.effort.clicks} keys=${driver.effort.keys} ms=${Date.now() - started}${findings.length ? ` | ${findings.join(" | ")}` : ""}`);
  }
  return { results, model };
}

