import { fixture, runSteps, session, verdicts } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { Browser } from "playwright";

/** 🔬️ Probe: after opening the fixture and inserting text, dumps every tree with its first rows, the Title textbox candidates and the text-layer toggles, to re-derive selectors against the current DOM. */
async function trees(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-selectors");
  try {
    await pane.open(fixture);
    await pane.page.waitForTimeout(4000);
    await pane.insertText("Move Marker", "1");
    await pane.page.waitForTimeout(2000);
    const dump = await pane.page.evaluate(() => ({
      trees: [...document.querySelectorAll('[role="tree"]')].map(tree => ({ id: tree.id, parent: tree.parentElement?.id, items: [...tree.querySelectorAll('[role="treeitem"]')].slice(0, 6).map(item => `${item.id.slice(-70)} | ${(item.textContent ?? "").trim().slice(0, 50)}`), count: tree.querySelectorAll('[role="treeitem"]').length })),
      titles: [...document.querySelectorAll("input")].filter(input => /title|titel/iu.test(`${input.getAttribute("aria-label") ?? ""} ${input.id}`)).map(input => `${input.id} | ${input.getAttribute("aria-label")}`),
      toggles: [...document.querySelectorAll('[id$=".engagement.toggle"]')].map(toggle => `${toggle.id} expanded=${toggle.getAttribute("aria-expanded")}`),
    }));
    await writeFile(join((await import("./journey-kit.ts")).out, "probe-selectors.json"), JSON.stringify(dump, null, 1));
    await pane.shot("probe-selectors");
    verdicts.push({ step: "probe-selectors", pass: true, evidence: dump });
  } finally { await pane.context.close(); }
}
await runSteps(["trees"], { trees });
