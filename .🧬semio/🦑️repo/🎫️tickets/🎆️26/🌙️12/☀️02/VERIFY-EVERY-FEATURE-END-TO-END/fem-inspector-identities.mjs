import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const [dimension, port] = process.argv.slice(2);
const url = "http://127.0.0.1:" + Number(port) + "/?plugin=fem" + dimension + "&role=editor";
const out = fileURLToPath(new URL("./🗑️generated/fem-inspector-identities-" + dimension + "/", import.meta.url));
const app = { ...APPS[dimension], url };
const browser = await chromium.launch();
const context = new Ctx(app, browser, { out, shots: out });
const result = [];
try {
  await context.init();
  await context.boot(180000);
  await context.workbench();
  for (const [pattern, group] of [[app.rows.material, "Materials"], [app.rows.section, "Sections"], [app.rows.loadCase, "Load Cases"]]) {
    await context.expandGroup(group);
    const row = await context.findRow(pattern);
    if (!row) {
      result.push({ group, absent: true });
      continue;
    }
    const attributes = locator => locator.evaluate(element => ({
      text: element.textContent?.trim().slice(0, 100),
      attributes: [...element.attributes].map(attribute => [attribute.name, attribute.value]),
    }));
    const before = await attributes(row);
    const oldSelection = await context.selection();
    await row.scrollIntoViewIfNeeded();
    await row.click();
    await context.until(async () => (await context.selection()).id !== oldSelection.id, 10000, 200);
    result.push({ group, before, after: await attributes(row), inspector: await context.selection() });
  }
  console.log(JSON.stringify(result));
} finally {
  await mkdir(out, { recursive: true });
  await writeFile(out + "/evidence.json", JSON.stringify(result, null, 2));
  await browser.close();
}
