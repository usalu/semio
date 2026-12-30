/** ⌨️ Moves focus to the new material page before keyboard traversal. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

export const materialPanel=join(root,"🧪️prototype/material-panel.ts");
export function materialPagerFocusUpdate(before=readFileSync(materialPanel,"utf8")){
  const digest=(text:string)=>createHash("sha256").update(text).digest("hex");
  assert.equal(digest(before),"96f62c6458c7178acea3274337bafa81a121126dd6dc3d7f69692b51542fd098");
  let after=before;
  for(const direction of ["--","++"]){
    const anchor="    state.page"+direction+";\n    render();";
    assert.equal(after.split(anchor).length,2);
    after=after.replace(anchor,"    state.page"+direction+";\n    render(true);");
  }
  return {file:materialPanel,after,entry:{
    file:relative(process.cwd(),materialPanel).replaceAll(String.fromCharCode(92),"/"),
    before:digest(before),after:digest(after),bytes:Buffer.byteLength(after),
  }};
}
