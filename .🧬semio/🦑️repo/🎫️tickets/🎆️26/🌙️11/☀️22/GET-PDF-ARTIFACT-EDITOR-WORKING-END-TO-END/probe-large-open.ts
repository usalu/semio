import { join } from "node:path";
import { chromium, root, session, out } from "./journey-kit.ts";
import { mkdir } from "node:fs/promises";

/** 🐘️ Opens the 6.3 MB thesis in the 6260 pane and prints the open notice, the page rows and every console line.
 * Usage: `bun probe-large-open.ts [en-US|de-DE]` from the workspace root. */
const thesis = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf");
await mkdir(out, { recursive: true });
const locale = (process.argv[2] ?? "en-US") as "en-US" | "de-DE";
const browser = await chromium.launch();
const s = await session(browser, locale, `large-${locale}`);
const started = Date.now();
const result = await s.open(process.argv[3] ?? thesis);
console.log("notice", JSON.stringify(result.notice), "after ms", Date.now() - started);
console.log("rows", JSON.stringify((await s.pageRows()).slice(0, 5)));
console.log("alerts", JSON.stringify(await s.alerts()));
console.log("faults", JSON.stringify(s.faults.slice(0, 5)));
await s.shot(`large-${locale}`);
await browser.close();
