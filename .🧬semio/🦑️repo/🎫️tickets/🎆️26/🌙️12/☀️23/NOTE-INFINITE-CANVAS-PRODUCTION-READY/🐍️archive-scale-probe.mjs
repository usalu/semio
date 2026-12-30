import { copyFileSync } from "node:fs";
import { join } from "node:path";
import { blocks, clearNote, journey, openFile, until } from "./🐍️journey-lib.mjs";

await journey("archive-scale-probe", async (page, { out, check, expect }) => {
  const file = join(out, "edits.semio-archive");
  copyFileSync(join(import.meta.dirname, "🗑️generated/verify/records/edits-300-gap-400ms.archive"), file);
  await clearNote(page);
  await openFile(page, file);
  const all = await until(page, (items) => items.length > 0, 90000);
  const notices = await page.locator("[data-semio-transient-notice]").allInnerTexts();
  console.log("ARCHIVE", all.length, notices);
  check("existing 300-edit archive opens", all.length > 0, { blocks: all.length, notices });
  if (notices.length) expect(/notice/u);
});
