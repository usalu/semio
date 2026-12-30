/** ⌨️ Restores the actual parent material row after returning from its detail. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

export function materialTreeFocusUpdate(){
  const file=join(root,"🧪️prototype/material-panel.ts"),before=readFileSync(file,"utf8");
  const digest=(text:string)=>createHash("sha256").update(text).digest("hex");
  assert.equal(digest(before),"2a3da0df907f5016a1171bfd62cc5624214991c88bf64dc190bd814b87f72fd7");
  const anchor="    state.path.pop();\n    state.page = 0;\n    render(true);";
  assert.equal(before.split(anchor).length,2);
  const after=before.replace(anchor,`    const previous = state.path.pop();
    if (previous === undefined) return;
    state.page = Math.floor(previous / pageSize);
    render();
    const row = elements.rows.querySelectorAll("button").item(previous % pageSize);
    (row ?? elements.title).focus();`);
  return {file,after,entry:{file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:digest(before),after:digest(after),bytes:Buffer.byteLength(after)}};
}
