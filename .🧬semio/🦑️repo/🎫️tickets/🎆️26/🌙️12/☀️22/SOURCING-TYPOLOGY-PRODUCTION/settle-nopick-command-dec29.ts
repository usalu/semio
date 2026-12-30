/** 🫙️ The editing journey's path to the same: restock by the `stockFromCatalogue` command, then "No example" through its command form, `TRIES` times; prints the rows left and, on failure, what the console said. usage (cwd S26): SOURCING_URL=… LABEL=name bun settle-nopick-command-dec29.ts */
import "./journeys/setup.ts";
import { chromium, commandKit } from "../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { open, tableRows } from "./journeys/ui.ts";

const tries = Number(process.env.TRIES ?? 8);
const browser = await chromium.launch();
const editor = await open(browser, "en");
const { page, settle, eventually, pool } = editor;
const commands = commandKit(page, settle, eventually);
const spoken: string[] = [];
page.on("console", (message) => { if (message.type() === "error" || /refused|superseded|cancelled/i.test(message.text())) spoken.push(`${Math.round(performance.now())} ${message.text().slice(0, 300)}`); });
const rows = () => tableRows(pool());
let wrong = 0;
for (let attempt = 0; attempt < tries; attempt += 1) {
  spoken.length = 0;
  await commands.open("stockFromCatalogue");
  await eventually(async () => { if ((await rows()) !== 282) throw new Error(`rows ${await rows()}`); }, 150_000);
  await commands.commandForm("setActiveExample", { exampleId: 0 });
  const emptied = await page.waitForFunction(() => /\b0 of 0 objects/u.test(document.body.innerText), undefined, { timeout: 40_000 }).then(() => true, () => false);
  console.log(process.env.LABEL, "try", attempt, "emptied", emptied, emptied ? "" : `rows ${await rows()}`);
  if (!emptied) { wrong += 1; for (const line of spoken.slice(-8)) console.log("   ", line); }
  await commands.commandForm("setActiveExample", { exampleId: 1 });
  await page.waitForFunction(() => /\b30 of 30 objects/u.test(document.body.innerText), undefined, { timeout: 90_000 }).catch(() => undefined);
}
console.log(process.env.LABEL, "wrong", wrong, "of", tries);
await browser.close();
