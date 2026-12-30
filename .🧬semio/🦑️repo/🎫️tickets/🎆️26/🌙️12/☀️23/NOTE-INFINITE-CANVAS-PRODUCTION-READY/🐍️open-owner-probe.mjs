import { join } from "node:path";
import { blocks, journey, newDocument, scene } from "./🐍️journey-lib.mjs";

await journey("open-owner-probe", async (page, { check, expect, out }) => {
  const source = (await scene(page)).document.id;
  const waiting = page.waitForEvent("filechooser");
  await page.locator('[id="framework.document.open"]').click();
  const chooser = await waiting;
  await newDocument(page);
  let replacement;
  for (let i = 0; i < 120; i++) {
    replacement = (await scene(page))?.document?.id;
    if (replacement && replacement !== source) break;
    await page.waitForTimeout(250);
  }
  check("another document is active before the chooser returns", Boolean(replacement && replacement !== source), { source, replacement });
  const before = await blocks(page);
  expect(/notice/u);
  await chooser.setFiles(join(out, "..", "import-and-reload", "note.semio-archive"));
  await page.waitForTimeout(10000);
  const after = await scene(page);
  check("the old chooser cannot replace the new document", after?.document?.id === replacement && (await blocks(page)).length === before.length, { replacement, actual: after?.document?.id });
});
