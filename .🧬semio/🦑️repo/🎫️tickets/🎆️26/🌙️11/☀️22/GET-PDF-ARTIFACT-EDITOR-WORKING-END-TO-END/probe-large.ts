import { out, root, runSteps, session, verdicts } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { Browser } from "playwright";

/** 🔬️ Probe: opens the bachelor thesis and dumps the Title candidates, the page rows and a screenshot, to see why the Title textbox is absent after the large open. */
const thesis = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf");
async function large(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-large");
  try {
    const opened = await pane.open(thesis, 600_000);
    const dump: Record<string, unknown> = { opened };
    for (const wait of [5000, 20000, 40000]) {
      await pane.page.waitForTimeout(wait);
      dump[`after${wait}`] = await pane.page.evaluate(() => ({
        inputs: [...document.querySelectorAll("input")].filter(input => /title|titel/iu.test(`${input.getAttribute("aria-label") ?? ""} ${input.id}`)).map(input => `${input.id.slice(-60)} | ${input.getAttribute("aria-label")} | ${input.value}`),
        pageRows: [...new Set((document.body.textContent ?? "").match(/Page \d+ \/ \d+/gu) ?? [])].slice(0, 3),
        text: document.body.innerText.slice(0, 400),
      }));
    }
    await pane.shot("probe-large");
    await writeFile(join(out, "probe-large.json"), JSON.stringify(dump, null, 1));
    verdicts.push({ step: "probe-large", pass: true, evidence: dump });
  } finally { await pane.context.close(); }
}
await runSteps(["large"], { large });
