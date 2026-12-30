import "./setup.ts";
import { chromium } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { open } from "./ui.ts";

/** 🖱️ Plain click then Ctrl/Cmd click a given time later: which rows end up selected; and `a` pressed a given time after a click: which row it curates. */

const [BEAM, COLUMN, IPE, SLAB] = ["wood-beams-gl24h-100x400", "wood-columns-glulam-200-200", "steel-profiles-ipe-200", "wood-slabs-clt-160-5s"];
const browser = await chromium.launch();
const editor = await open(browser, "de");
const { page, settle } = editor;
const cell = (id: string) => editor.row(id).locator("td").nth(1);
const selected = () => editor.pool().locator('tbody tr[data-active="true"]').evaluateAll(rows => rows.map(row => row.getAttribute("data-row-id")!.split("-").slice(0, 2).join("-")));
for (const gap of [0, 150, 900]) for (let turn = 0; turn < 4; turn++) {
  await cell(BEAM).click();
  for (const id of [COLUMN, IPE, SLAB]) await cell(id).click({ modifiers: ["ControlOrMeta"] });
  await settle(3000);
  const four = (await selected()).length;
  await cell(BEAM).click();
  await settle(gap);
  await cell(IPE).click({ modifiers: ["ControlOrMeta"] });
  await settle(3000);
  console.log("gap", gap, "from", four, "then click + ctrl-click =>", JSON.stringify(await selected()));
}
const count = async (id: string) => Number(await editor.row(id).getByRole("spinbutton").first().inputValue());
for (const gap of [0, 150, 900]) for (let turn = 0; turn < 4; turn++) {
  const [first, second] = turn % 2 ? [BEAM, IPE] : [IPE, BEAM];
  await cell(first).click();
  await settle(2000);
  const before = [await count(first), await count(second)];
  await cell(second).click();
  await settle(gap);
  await page.keyboard.press("a");
  await settle(4000);
  console.log("a", gap, "after clicking the second row: first", (await count(first)) - before[0]!, "second", (await count(second)) - before[1]!);
}
await browser.close();
