/** 🌐️ Runs `topology-steps.mjs` in Chromium, once for every kernel path given. */
import { join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const script = await Bun.file(join(import.meta.dir, "topology-steps.mjs")).text();
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium" });
try {
  for (const kernel of process.argv.slice(2)) {
    const entry = join(import.meta.dir, "🗑️generated", "speed", "steps-entry.mjs");
    await Bun.write(entry, script.replace(/const \{ MeshTopologyBuilder \} = .*;/, `import { MeshTopologyBuilder } from ${JSON.stringify(kernel)};`).replace("process.env.BUDGET ?? 1024", "1024"));
    const built = await Bun.build({ entrypoints: [entry], target: "browser" });
    if (!built.success) throw new AggregateError(built.logs, "build topology steps");
    const page = await browser.newPage();
    const done = [];
    page.on("console", (message) => done.push(message.text()));
    await page.addScriptTag({ content: await built.outputs[0].text(), type: "module" });
    while (done.length < 4) await page.waitForTimeout(500);
    console.log(kernel.split("/").pop() === "topology-before.ts" ? "before" : "after");
    for (const line of done) console.log(" ", line);
    await page.close();
  }
} finally {
  await browser.close();
}
