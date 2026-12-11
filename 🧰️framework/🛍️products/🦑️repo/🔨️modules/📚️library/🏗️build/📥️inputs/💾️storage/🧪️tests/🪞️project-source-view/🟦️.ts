/** 🪞️ Contract: a context that reads a held snapshot can name its projection, so a child process can open the same one: inside it the paths of the original workspace map to the snapshot, outside there is none.
 * @see ../../🟨️.mjs */
import {expect,test} from "bun:test";
import {buildGraphProjectSourceViewV1,projectSourcePathV1,withBuildGraphProjectSourceV1} from "../../🟨️.mjs";

test("the view is the projection of the context and maps original paths to the snapshot",async()=>{
 expect(buildGraphProjectSourceViewV1()).toBeUndefined();
 const seen=await withBuildGraphProjectSourceV1("/w/original","/w/snapshot",async()=>({view:buildGraphProjectSourceViewV1(),mapped:projectSourcePathV1("/w/original/lib/x.ts"),outside:projectSourcePathV1("/elsewhere/y.ts")}));
 expect(seen.view).toEqual({workspace:"/w/original",sourceRoot:"/w/snapshot"});
 expect(seen.mapped).toBe("/w/snapshot/lib/x.ts");expect(seen.outside).toBe("/elsewhere/y.ts");
 expect(buildGraphProjectSourceViewV1()).toBeUndefined();
});

test("a child that opens the handed view maps the same way",async()=>{
 const view=await withBuildGraphProjectSourceV1("/w/original","/w/snapshot",async()=>buildGraphProjectSourceViewV1()!);
 const mapped=await withBuildGraphProjectSourceV1(view.workspace,view.sourceRoot,async()=>projectSourcePathV1("/w/original/🧰️framework/x.ts"));
 expect(mapped).toBe("/w/snapshot/🧰️framework/x.ts");
});
