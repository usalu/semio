import { blocks, clearNote, deliver, journey, spot } from "./🐍️journey-lib.mjs";

await journey("large-text-drop", async (page, { check }) => {
  await clearNote(page);
  const text = "A line of the large text file with several words in it.\n".repeat(11000);
  await deliver(page, "drop", { files: [{ name: "large.txt", type: "text/plain", text }] }, await spot(page, 0.5, 0.5));
  for (let i = 0; i < 30; i++) {
    await page.waitForTimeout(500);
    const all = await blocks(page);
    const notices = await page.locator("[data-semio-transient-notice], [role=alert]").allInnerTexts();
    if (all.length || notices.length) {
      console.log("DROP", (i + 1) / 2, all.map((b) => b.kind), notices);
      check("drop settled", true);
      return;
    }
  }
  check("drop settled", false);
});
