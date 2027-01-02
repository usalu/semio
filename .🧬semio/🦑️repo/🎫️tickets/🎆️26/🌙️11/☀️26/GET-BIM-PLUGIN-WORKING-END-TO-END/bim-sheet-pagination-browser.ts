import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { openFile, openWith, chooseBim } from "./bim-acceptance-gaps.ts";
import { createDriver, launchEditorPage, type Driver } from "./bim-editor-driver.ts";
import { exactOutlinePagesAcceptanceV1 } from "./bim-outline-exact-pages.ts";
import { sheetPaginationFixtureV1, verifySheetPaginationSnapshotV1 } from "./bim-sheet-pagination-fixture.ts";

const housePath = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json";
const timeout = 30_000;

async function showOutline(driver: Driver) {
  await driver.show("sheet");
  const name = driver.language === "de" ? "Blatt" : "Sheet";
  const surface = driver.surface("sheet");
  const button = surface.getByRole("button", {name,exact:true});
  await button.waitFor({state:"visible",timeout});
  await button.focus();
  await driver.press("Enter");
  const list = surface.getByRole("listbox", {name,exact:true});
  await list.waitFor({state:"visible",timeout});
  return {list,name};
}

async function openModel(driver: Driver, path: string, walls: number) {
  const dialog = openWith(driver);
  const opened = driver.page.locator('[data-notice-code="shell.documentTransfer.file-opened"], [data-notice-code="shell.documentTransfer.file-opened-converted"]')
    .filter({hasText:basename(path)}).first();
  await openFile(driver,path);
  await dialog.or(opened).first().waitFor({state:"visible",timeout:120_000});
  if (await dialog.isVisible()) {
    await chooseBim(driver,dialog);
    await opened.waitFor({state:"visible",timeout:120_000});
  }
  const deadline = Date.now()+120_000;
  while ((await driver.counts()).wall !== walls && Date.now()<deadline) await driver.settle(500);
  assert.equal((await driver.counts()).wall,walls,"The Sheet pagination model did not open");
  await driver.idle();
}

async function exportModel(driver: Driver, filename: string): Promise<unknown> {
  await driver.show("plan");
  const bytes = await driver.download(filename,()=>driver.action("plan","exportModel",{format:"json"}));
  return JSON.parse(bytes.toString("utf8"));
}

/** ⌨️ Uses a real keyboard and native model exports to prove Sheet viewport paging and selection. */
export async function sheetPaginationBrowserV1(origin: string, output: string, component: string, sourceRoot: string) {
  assert.match(component,/^[a-f0-9]{64}$/u);
  const house = JSON.parse(await readFile(join(sourceRoot,housePath),"utf8"));
  const fixture = sheetPaginationFixtureV1(house);
  const walls = Object.keys(house.walls).length;
  assert.ok(walls>0,"Expected real House geometry");
  const results: Array<{language:"en"|"de";targets:number;selected:string}> = [];
  for (const language of ["en","de"] as const) {
    const folder = join(output,language);
    await mkdir(folder);
    const { browser,page,errors } = await launchEditorPage(language);
    try {
      const driver = createDriver(page,origin,folder,language);
      const path = join(folder,"sheet-pagination-input.json");
      await writeFile(path,JSON.stringify(fixture.model),{flag:"wx"});
      await driver.boot();
      await openModel(driver,path,walls);
      const orderedIds = verifySheetPaginationSnapshotV1(await exportModel(driver,"sheet-pagination-before.json"),fixture);
      const selected = orderedIds[0]!;
      const {list,name} = await showOutline(driver);
      await driver.press("Home");
      const first = list.getByRole("option").first();
      const activeId = await first.getAttribute("id");
      assert.ok(activeId && await list.getAttribute("aria-activedescendant")===activeId,"Home did not focus the first viewport");
      assert.equal(await first.getAttribute("data-outline-target"),selected);
      await driver.press("Space");
      const chosen = list.getByRole("option",{selected:true});
      await chosen.first().waitFor({state:"visible",timeout});
      assert.equal(await chosen.count(),1,"Keyboard selection chose multiple viewports");
      assert.equal(await chosen.first().getAttribute("data-outline-target"),selected);
      await exactOutlinePagesAcceptanceV1(driver,"sheet",name,{orderedIds,pageSize:fixture.pageSize,selectedIds:new Set([selected])});
      await driver.press("Escape");
      verifySheetPaginationSnapshotV1(await exportModel(driver,"sheet-pagination-after.json"),fixture);
      assert.deepEqual(errors,[],"Sheet pagination browser reported page errors");
      results.push({language,targets:orderedIds.length,selected});
    } finally { await browser.close(); }
  }
  await writeFile(join(output,"sheet-pagination-result.json"),JSON.stringify({component,results},null,2)+"\n",{flag:"wx"});
}

if (import.meta.main) {
  const {BIM_SMOKE_URL:origin,BIM_SMOKE_OUTPUT_DIR:output,BIM_SMOKE_COMPONENT_SHA256:component,BIM_SOURCE_ROOT:sourceRoot}=process.env;
  assert.ok(origin && output && component && sourceRoot && process.env.BIM_COMPACT_SITE==="1","Expected a prepared compact BIM candidate scenario");
  await sheetPaginationBrowserV1(origin,output,component,sourceRoot);
}
