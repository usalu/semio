import { runSteps, session, unfoldActionsRail } from "./journey-kit.ts";
import type { Browser } from "playwright";
import { join } from "node:path";
const content = join(import.meta.dir, "🗑️generated/fixtures/content.pdf");
const sleep = (ms: number) => new Promise(r => setTimeout(r, ms));
async function explore(browser: Browser) {
  const pane = await session(browser, "en-US", "explore10");
  try {
    await pane.open(content);
    await unfoldActionsRail(pane.page);
    await sleep(2500);
    const small = join(import.meta.dir, "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    console.log("size", (await Bun.file(small).arrayBuffer()).byteLength);
    const b64 = `data:application/pdf;base64,${Buffer.from(await Bun.file(small).arrayBuffer()).toString("base64")}`;
    await pane.act("merge-document", { page: "3", payload: b64, extra: "1" });
    for (let i = 0; i < 40; i++) { await sleep(1000); if ((await pane.text()).includes("Page 3 / 3")) { console.log("merged after", i + 1, "s"); break; } }
    console.log("rows", (await pane.text()).split("\n").map(l => l.trim()).filter(l => /^Page \d+ \/ \d+$/.test(l)).join("|"));
    await pane.shot("explore10-tasks");
    await pane.shot("explore10");
  } finally { await pane.context.close(); }
}
await runSteps(["explore"], { explore });
