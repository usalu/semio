import type { Driver } from "./bim-editor-driver.ts";
import { readMountedIfcModelV1 } from "./bim-mounted-ifc-model.ts";
import { centeredWallFixtureV1,verifyCenteredWallModelV1 } from "./bim-ifc-wall-body-model.ts";

/** 🖼️ Opens the real IFC, verifies native axes and selects a wall in the mounted Plan outline. */
export async function ifcWallBodyMountedV1(driver: Driver) {
  const checked=verifyCenteredWallModelV1(await readMountedIfcModelV1(driver,"ifc-wall-body-centered.ifc",centeredWallFixtureV1().source));
  const surface=driver.surface("plan"),name=driver.language==="de"?"Grundrisselemente":"Floor plan elements";
  const trigger=surface.getByRole("button",{name,exact:true});
  await trigger.waitFor({state:"visible",timeout:30_000});
  await trigger.focus();await driver.press("Enter");
  const list=surface.getByRole("listbox",{name,exact:true});await list.waitFor({state:"visible",timeout:30_000});
  const options=list.getByRole("option"),targets:string[]=await options.evaluateAll((rows:HTMLElement[])=>rows.map(row=>row.getAttribute("data-outline-target")??""));
  const at=targets.findIndex(id=>checked.ids.includes(id));
  if(at<0)throw new Error("Mounted Plan outline lacks a verified IFC wall");
  await driver.press("Home");for(let index=0;index<at;index++)await driver.press("ArrowDown");
  const option=options.nth(at),id=await option.getAttribute("id");
  if(!id||await list.getAttribute("aria-activedescendant")!==id)throw new Error("Plan outline did not focus the IFC wall");
  await driver.press("Space");
  await driver.page.waitForFunction((nodeId:string)=>document.getElementById(nodeId)?.getAttribute("aria-selected")==="true",id,{timeout:30_000});
  return {walls:checked.walls,selected:targets[at]};
}
