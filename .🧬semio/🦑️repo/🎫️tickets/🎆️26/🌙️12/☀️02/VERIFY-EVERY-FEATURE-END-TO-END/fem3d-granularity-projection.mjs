import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const app = { ...APPS["3d"], url: "http://127.0.0.1:6249/?plugin=fem3d&role=editor" };
const out = fileURLToPath(new URL("./🗑️generated/fem3d-granularity-select-all/", import.meta.url));
await mkdir(out, { recursive: true });
const browser = await chromium.launch();
const context = new Ctx(app, browser, { out, shots: out });
const samples = [];
const scene = () => context.modelPanel().locator(".semio-world-3d-host").first().evaluate(element =>
  Object.fromEntries([...element.attributes].filter(attribute => /selection-json|interaction-json|granular/i.test(attribute.name)).map(attribute => [attribute.name, JSON.parse(attribute.value)])));
const label = context.actionLabel.bind(context);
context.actionLabel = id => id === "setInteractionGranularity" ? /^Set Granularity…?$/u : label(id);

try {
  await context.init();
  await context.boot(180000);
  const counts = await context.counts();
  samples.push({ counts, initial: await scene() });
  for (const [granularityId, group, kind] of [["node", "Nodes", "Node"], ["element", "Elements", "Element"]]) {
    assert.ok(counts?.[group] > 0, "Demo count for " + group);
    const action = await context.runAction("setInteractionGranularity", { domainId: "fem3d", granularityId });
    assert.equal(action.pass, true, action.observed);
    assert.match(action.observed, /args=\[(?:domainId,granularityId|granularityId,domainId)\]/u);
    const cleared = await context.runAction("clearSelection", {}, { verify: { pre: async () => 0, post: async () => (await context.selection()).summary }, timeout: 30000 });
    assert.equal(cleared.pass, true, cleared.observed);
    let selection;
    const selected = await context.runAction("selectAll", {}, { verify: { pre: async () => 0, post: async () => {
      selection = await context.selection();
      return selection.n === counts[group] && new RegExp("\\b" + kind + "\\b").test(selection.text);
    } }, timeout: 35000 });
    samples.push({ granularityId, action, selected, selection, after: await scene() });
    assert.equal(selected.pass, true, JSON.stringify(samples.at(-1)));
  }
  console.log(JSON.stringify(samples.map(x => ({ id: x.granularityId, selected: x.selection?.n }))));
} finally {
  await writeFile(out + "/evidence.json", JSON.stringify(samples, null, 2));
  await browser.close();
}

