import {expect} from "bun:test";
import type {Page} from "playwright";
import fixture from "./dwg-layer-lock-fixture.json" with {type:"json"};

/** 🧪️ Held scenario: invoked only with the packed-origin suite's real browser helpers. */
export async function exerciseDwgLayerLock(page:Page,driver:Readonly<{
 start:(page:Page,window:string)=>Promise<void>;
 picture:(page:Page,changedFrom?:Buffer)=>Promise<Buffer>;
 drawLine:(page:Page,points:readonly (readonly number[])[],before:Buffer,tool:string)=>Promise<Buffer>;
}>):Promise<void>{
 await driver.start(page,fixture.drawing);
 const tab=(name:string)=>page.getByRole("tab",{name,exact:true}).first();
 const panel=(name:string)=>page.getByRole("tabpanel",{name,exact:true}).first();
 await tab(fixture.layers).click();
 const layers=panel(fixture.layers),name=layers.getByLabel(fixture.newLayer,{exact:true});
 await name.fill(fixture.layer);
 await name.press("Tab");
 await layers.getByRole("button",{name:fixture.makeCurrent,exact:true}).click();
 await layers.getByRole("button",{name:fixture.currentLabel,exact:true}).waitFor({state:"visible"});
 await driver.drawLine(page,fixture.points,await driver.picture(page),fixture.line);
 await page.getByRole("button",{name:fixture.select,exact:true}).first().click();
 const surface=page.locator('[data-drawing-surface][data-controller-id*="dwg"]').first(),box=await surface.boundingBox();
 if(!box)throw Error("DWG surface bounds required");
 await page.mouse.click(box.x+box.width*fixture.pick[0]!,box.y+box.height*fixture.pick[1]!);
 await tab(fixture.properties).click();
 const properties=panel(fixture.properties);
 await properties.getByText(fixture.selected,{exact:true}).waitFor({state:"visible"});
 await properties.getByText(fixture.selectedLayer,{exact:true}).waitFor({state:"visible"});
 await tab(fixture.layers).click();
 await layers.getByRole("button",{name:fixture.lock,exact:true}).click();
 await layers.getByRole("button",{name:fixture.unlock,exact:true}).waitFor({state:"visible"});
 await tab(fixture.properties).click();
 const locked=await driver.picture(page);
 await properties.getByRole("button",{name:fixture.delete,exact:true}).click();
 await page.getByText(fixture.lockedNotice,{exact:false}).first().waitFor({state:"visible",timeout:30000});
 await properties.getByText(fixture.selected,{exact:true}).waitFor({state:"visible"});
 expect((await driver.picture(page)).equals(locked)).toBe(true);
 await tab(fixture.layers).click();
 await layers.getByRole("button",{name:fixture.unlock,exact:true}).click();
 await layers.getByRole("button",{name:fixture.lock,exact:true}).waitFor({state:"visible"});
 await tab(fixture.properties).click();
 await properties.getByRole("button",{name:fixture.delete,exact:true}).click();
 await properties.getByText(fixture.empty,{exact:true}).waitFor({state:"visible",timeout:30000});
 expect((await driver.picture(page,locked)).equals(locked)).toBe(false);
}
