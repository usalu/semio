/** 💾 Reopens an edited large IFC draft offline and renders its acknowledged selected body. */
import assert from "node:assert/strict";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,openFixture,rows,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";

const expected=process.env.IFC_POC_TEST_MANIFEST;
assert.ok(expected);
assert.equal((await inventory()).sha256,expected);
const witness=rows[0],{server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
try{
  const context=await browser.newContext({acceptDownloads:true});
  const page=await context.newPage();
  const original=await openFixture(page,origin,witness.file);
  await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
  await selectProduct(page,witness.id);
  const title="Offline IFC space";
  await page.locator("#name").fill(title);
  await page.locator("#apply").click();
  await page.waitForFunction(()=>!(document.querySelector("#undo") as HTMLButtonElement).disabled);
  const edited=await exactExport(page);
  assert.ok(edited.includes(Buffer.from(title)));
  await page.locator("#draft-save").click();
  await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
  await context.setOffline(true);
  assert.equal((await page.reload())?.status(),200);
  await page.locator("#editor").waitFor({state:"visible"});
  await restoreProbeDraft(page);
  const hiddenSibling = process.argv.includes("--hidden-sibling");
  if (hiddenSibling) {
    await selectProduct(page,witness.prior);
    await page.locator("#hide-selection:enabled").click();
    await page.locator('#hide-selection[aria-pressed="true"]:enabled').waitFor();
  }
  await selectProduct(page,witness.id);
  assert.equal(await page.locator("#name").inputValue(),title);
  assert.equal(await page.locator("#focus-selection").isEnabled(),false);
  await page.locator("#selected-preview").focus();
  await page.keyboard.press("Enter");
  await page.waitForFunction(()=>document.querySelector('#selected-preview + [role="status"]')?.textContent==="Body loaded.",null,{timeout:60000});
  assert.equal(await page.evaluate(()=>document.activeElement?.id),"focus-selection");
  assert.deepEqual(await exactExport(page),edited);
  if (hiddenSibling) {
    await selectProduct(page,witness.prior);
    assert.equal(await page.locator("#hide-selection").getAttribute("aria-pressed"),"true");
    assert.equal(await page.locator("#focus-selection").isEnabled(),false);
  }
  await page.locator("#undo").click();
  await page.waitForFunction(()=>!(document.querySelector("#redo") as HTMLButtonElement).disabled);
  assert.deepEqual(await exactExport(page),original);
  console.log(JSON.stringify({manifest:expected,file:witness.file,product:witness.id,offlineBody:true,hiddenSibling,editedBytesExact:true,undoExact:true}));
}finally{await browser.close();await closeStaticSite(server)}
