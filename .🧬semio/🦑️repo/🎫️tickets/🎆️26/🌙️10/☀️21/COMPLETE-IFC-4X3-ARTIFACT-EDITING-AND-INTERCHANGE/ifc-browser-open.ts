import {expect} from "bun:test";
import type {Page} from "playwright";

export async function awaitIfcBrowserOpen(page:Page,filename:string,confirmReplacement=false):Promise<void> {
  const replacement=page.locator("#replace-model");
  if(confirmReplacement) {
    await replacement.waitFor({state:"visible",timeout:5000});
    await page.locator("#replace-model-confirm").click({timeout:5000});
  }
  await page.waitForFunction(name=>document.querySelector("#document-filename")?.textContent===name&&
    document.querySelector<HTMLButtonElement>("#export")?.disabled===false,filename,{timeout:10000});
  expect(await replacement.isVisible()).toBe(false);
}
