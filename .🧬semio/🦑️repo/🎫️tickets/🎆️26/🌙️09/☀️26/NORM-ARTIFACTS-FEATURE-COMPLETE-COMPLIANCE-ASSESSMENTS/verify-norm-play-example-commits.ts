/** 🧾️ Cross-check published example acknowledgements in Chromium against SQLite. */
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import { readExampleCommitV1, normRouteChromiumV1 } from "../../../../../../../✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🏃️driver/🟦️.ts";

type Case = Readonly<{
  name: string;
  target: string;
  after: number;
  id: string | null;
  sequence: string | null;
  result: number | null;
}>;

const cases: readonly Case[] = JSON.parse(await readFile(new URL("./norm-play-example-commits.json", import.meta.url), "utf8"));
const database = new Database(":memory:");
const reference = database.query(`
  WITH input(id, target, seq, previous) AS (VALUES (?, ?, ?, ?))
  SELECT CASE WHEN id = target AND seq NOT GLOB '*[^0-9]*'
    AND CAST(seq AS INTEGER) BETWEEN previous + 1 AND 9007199254740991
    THEN CAST(seq AS INTEGER) END AS receipt FROM input
`);
const browser = await normRouteChromiumV1().launch({ args: ["--disable-gpu"] });
try {
  const page = await browser.newPage();
  await page.setContent('<button id="fixture" role="combobox">Example</button>');
  for (const row of cases) {
    await page.locator("#fixture").evaluate((picker, { id, sequence }) => {
      picker.removeAttribute("data-example-committed-id");
      picker.removeAttribute("data-example-commit-sequence");
      if (id !== null) picker.setAttribute("data-example-committed-id", id);
      if (sequence !== null) picker.setAttribute("data-example-commit-sequence", sequence);
    }, row);
    const observed = await page.evaluate(readExampleCommitV1, { selector: "#fixture", id: row.target, after: row.after });
    const sql = (reference.get(row.id, row.target, row.sequence, row.after) as { receipt: number | null }).receipt;
    if ((observed === false ? null : observed) !== row.result || sql !== row.result) throw new Error(row.name);
  }
  console.log(`Chromium and SQLite agreed on ${cases.length} example acknowledgement cases.`);
} finally {
  await browser.close();
  database.close();
}
