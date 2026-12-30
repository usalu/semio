import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import defaultTo from "lodash/defaultTo";
import cases from "./world-grid.json";
test("environment grid preference precedes the LOD hint",()=>{
  const source=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts","utf8");
  const start=source.indexOf("export function worldGridShown(");
  expect(start).toBeGreaterThanOrEqual(0);
  const end=source.indexOf("\n}\n",start);
  expect(end).toBeGreaterThan(start);
  const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end+2)).replace(/\bexport\s+(?=function\s+worldGridShown)/u,"");
  const shown=new Function(`${code};return worldGridShown;`)();
  for(const row of cases) {
    expect(shown(row.environment,row.lod)).toBe(row.expected);
    expect(defaultTo(row.environment?.grid,defaultTo(row.lod.showLodGrid,true))).toBe(row.expected);
  }
});
