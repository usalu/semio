/** 🧪 Receipt-pinned picker journey to be called from the existing workbook browser lane after the host read is enabled. */
import assert from "node:assert/strict";

export const pickerSteps = ["picker-cancel", "picker-keyboard-commit", "picker-saved-value"] as const;
export const pickerLabel = { en: "Allowed values", de: "Zulässige Werte" } as const;

type Journey = { expectSource(sheet:string,address:string,text:string): Promise<void>; select(sheet:string, address:string): Promise<void>; cell(sheet:string,address:string): any; expectCells(sheet:string, values:Record<string,string>, context:string): Promise<void>; s: { page: any; download(action:()=>Promise<void>,path:string,timeout:number):Promise<{ok:boolean}>; clickAction(id:string):Promise<void> } };

/** 🎹 Run only against a candidate whose live-window authority and picker fixture are both mounted. */
export async function validationPickerJourney(j: Journey, locale:"en"|"de", sheet:string, address:string, original:string, chosen:string, output:string, openPicker:()=>Promise<void>, verifySaved:(path:string, value:string)=>void): Promise<void> {
  await j.expectSource(sheet,address,original);
  await j.select(sheet,address);
  const cell = j.cell(sheet,address);
  const input = cell.locator("input:not([readonly])").first();
  await input.waitFor({state:"visible",timeout:30_000});
  await input.fill(original);
  const picker = j.s.page.getByRole("combobox", {name: pickerLabel[locale]});
  assert.equal(await picker.count(), 0, "choices must not appear before the query trigger");
  await openPicker();
  await picker.waitFor({state:"visible",timeout:30_000});
  await picker.focus();
  await picker.press("Enter");
  const list = j.s.page.getByRole("listbox");
  await list.press("ArrowDown");
  await list.press("Escape");
  await list.waitFor({state:"hidden",timeout:30_000});
  assert.equal(await input.inputValue(), original, "cancelling must retain the draft");
  await picker.focus();
  await picker.press("Enter");
  const option = j.s.page.getByRole("option", {name:chosen, exact:true});
  await option.waitFor({state:"visible",timeout:30_000});
  assert.equal((await list.getByRole("option").last().innerText()).trim(), chosen, "fixture must choose the last visible option");
  await list.press("End");
  await list.press("Enter");
  await j.expectCells(sheet,{[address]:chosen},"keyboard choice committed through SetCell");
  const saved = await j.s.download(async()=>{ await j.s.clickAction("saveArtifactFile"); },output,180_000);
  assert(saved.ok, "picker result workbook did not download");
  verifySaved(output,chosen);
}
