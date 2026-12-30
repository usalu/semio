import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import ts from "typescript";
import {createRequire} from "node:module";
const local=createRequire(import.meta.url);
const api={};
for(const module of ["🪟️tree-windows","📊️table-window"]){
  const code=readFileSync(process.env.ROOT+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/"+module+"/🟦️.ts","utf8");
  const js=ts.transpileModule(code,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2023}}).outputText;
  Function("exports","require",js)(api,id=>id.includes("react-port")?local("react"):id.includes("tree-windows")?api:{});
}
for (const row of JSON.parse(readFileSync(new URL("./columns.json",import.meta.url)))) {
  const scroller={ownerDocument:{defaultView:{getComputedStyle:()=>({direction:row.direction})}},clientWidth:384,clientHeight:480,scrollTop:0,scrollLeft:row.left};
  const logical=api.tableInlineSignV1(scroller)*row.left;
  assert.equal(api.tableColumnWindowRequestV1("bill",30,logical,384).offset,row.offset);
  api.scrollTableCellV1(scroller,1,8,24,0,0);
  assert.equal(scroller.scrollLeft,row.moved);
}
console.log("Both directions agree on the visible and keyboard-selected columns");
