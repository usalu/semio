import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import cases from "./ifc-r129-fit-cases.json";
import { applyFitOrientation } from "./ifc-r129-fit-overlay.ts";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const original = await readFile(resolve(root, "viewport-input.ts"), "utf8");
const landed = original.includes("const fit = () => { camera.zoom = 1; camera.panX = 0; camera.panY = 0; redraw(); };");
const code = landed ? undefined : new Bun.Transpiler({loader:"ts"}).transformSync(applyFitOrientation(original).replace("./render.ts", pathToFileURL(resolve(root,"render.ts")).href));
const module = await import(code === undefined ? pathToFileURL(resolve(root, "viewport-input.ts")).href : `data:text/javascript;base64,${Buffer.from(code).toString("base64")}`);
test("fit and Home preserve orbit and restore framing; presets retain explicit reset", () => {
 for (const row of cases.cases) for (const home of [false,true]) {
  const camera = {...row.before}; let redraws = 0;
  const canvas:any = {clientWidth:1000,clientHeight:800,dataset:{},addEventListener(){}};
  const input = module.connectViewportInput(canvas,camera,()=>redraws++,()=>{},()=>{});
  if(home) { let prevented=false; canvas.onkeydown({key:"Home",preventDefault(){prevented=true}}); expect(prevented).toBe(true); } else input.fit();
  expect(camera).toEqual(row.after); expect(redraws).toBe(1);
  input.setDirection("front"); expect(camera).toEqual({yaw:0,pitch:0,zoom:1,panX:0,panY:0});
  input.setDirection("orbit"); expect(camera).toEqual(module.initialCamera);
 }
});
