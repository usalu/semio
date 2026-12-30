/** 🧽️ A stored note with content of its own is cleared, an example is loaded on the empty note, and the page is reloaded:
 * the example must be there and the old content must not come back. Cases: the sample, the sample then a block added, the
 * blank example, and each with a second tab open. Usage: node 🐍️boot-clear-sample.mjs */
import { act, blocks, clearNote, journey, ready, until, url } from "./🐍️journey-lib.mjs";

const picker = (page) => page.locator('[id="playground.navbar.fixture"]').first();
const choose = async (page, name) => {
  await picker(page).click();
  await page.getByRole("option", { name, exact: true }).click();
  await page.waitForTimeout(5000);
};
const notices = async (page) => (await page.locator("[data-semio-transient-notice]").allInnerTexts()).map((text) => text.replace(/\s+/g, " ")).join(" | ");
const ids = async (page) => (await blocks(page)).map((block) => block.id);
const sticky = async (page) => {
  const before = await ids(page);
  await act(page, "addBlock", { kind: "note.sticky", x: 1100, y: 40 });
  const after = await until(page, (all) => all.length > before.length);
  await page.waitForTimeout(2500);
  return after.map((block) => block.id).find((id) => !before.includes(id));
};

for (const secondTab of [false, true]) {
  for (const variant of ["sample", "sample-then-edit", "blank"]) {
    await journey(`boot-clear-${variant}${secondTab ? "-two-tabs" : ""}`, async (page, tools) => {
      const size = (await blocks(page)).length;
      const old = await sticky(page);
      await page.reload();
      await ready(page);
      if (secondTab) await tools.open({ at: url });
      await page.bringToFront();
      await clearNote(page);
      await page.waitForTimeout(2500);
      tools.check("the stored note is cleared", (await blocks(page)).length === 0, (await blocks(page)).length);
      await choose(page, "Demo");
      let expected = size;
      if (variant === "blank") {
        await clearNote(page);
        await page.waitForTimeout(1500);
        await choose(page, "No example");
        expected = 0;
      }
      tools.check("the example is shown", (await blocks(page)).length === expected, { blocks: (await blocks(page)).length, notices: await notices(page) });
      if (variant === "sample-then-edit") {
        await sticky(page);
        expected = size + 1;
        tools.check("an edit after it lands in the example", (await blocks(page)).length === expected, { blocks: (await blocks(page)).length, notices: await notices(page) });
      }
      await page.reload();
      await ready(page);
      await page.waitForTimeout(5000);
      const after = await ids(page);
      tools.check("after a reload the old content does not come back", !after.includes(old), { blocks: after.length });
      tools.check("after a reload the example is there", after.length === expected, { expected, blocks: after.length, notices: await notices(page) });
    });
  }
}
