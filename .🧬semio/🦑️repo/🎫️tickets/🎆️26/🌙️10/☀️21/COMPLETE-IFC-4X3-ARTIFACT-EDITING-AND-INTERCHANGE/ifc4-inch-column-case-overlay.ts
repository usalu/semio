/** 🧪 Updates the registered depth fixtures to the exact source unit transport. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";

function replace(source:string,before:string,after:string):string{
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,()=>after);
}

/** 🪪 Rebinds the two legacy-shaped test expectations to the single current column wire. */
export function inchColumnCaseUpdates():Map<string,string>{
  const session=resolve(import.meta.dirname,"ifc-depth-inspection-session.test.ts");
  const owner=resolve(import.meta.dirname,"ifc-depth-inspection.test.ts");
  let stub=readFileSync(session,"utf8");
  stub=replace(stub,'value:"3000.",scale10:-3','value:mode==="inch"?"120.":"3000.",unit:mode==="inch"||mode==="invalid-unit"?{kind:"conversion",symbol:"in",numerator:"127",denominator:mode==="inch"?"5000":"5001"}:{kind:"si",scale10:-3}');
  stub=replace(stub,'expect([result.value,result.scale10]).toEqual(["3000.",-3]);','expect([result.value,result.unit]).toEqual(["3000.",{kind:"si",scale10:-3}]);\n  mode="inch";\n  const inches=await session.inspectColumnDepthAtRevision("r0",512n,"one",{});\n  expect([inches.value,inches.unit]).toEqual(["120.",{kind:"conversion",symbol:"in",numerator:"127",denominator:"5000"}]);\n  mode="invalid-unit";\n  await expect(session.inspectColumnDepthAtRevision("r0",512n,"one",{})).rejects.toThrow("ifc.depth.unit");');
  stub=replace(stub,'["open","column-depth-inspection","column-depth-inspection","column-depth-inspection","column-depth-inspection"]','["open",...Array(6).fill("column-depth-inspection")]');
  const source=replace(readFileSync(owner,"utf8"),'value,scale10:row.scale10,','value,unit:{kind:"si",scale10:row.scale10},');
  return new Map([[session,stub],[owner,source]]);
}
