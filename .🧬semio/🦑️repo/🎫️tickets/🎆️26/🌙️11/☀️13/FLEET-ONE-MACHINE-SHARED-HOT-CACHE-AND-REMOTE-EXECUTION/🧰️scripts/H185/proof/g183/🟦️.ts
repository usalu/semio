import {expect,test} from "bun:test";
import {assembleViewV1,viewScratchV1} from "../g181/🟦️.ts";
import fixture from "./🔣️.json";

test("The proof overlays below a ticket's scripts are scratch, every other path is not: each case equals the Python oracle",()=>{
 for(const row of fixture.cases)expect(viewScratchV1(row.path),row.path).toBe(row.scratch);
 expect(fixture.cases.filter(row=>row.scratch).length).toBeGreaterThan(2);
 expect(fixture.cases.filter(row=>!row.scratch).length).toBeGreaterThan(6);
});

test("The view leaves untracked scratch out, so two machines that differ only by a lane's proof overlay have the same digest; a tracked or modified file below a proof folder stays",()=>{
 const view=assembleViewV1(fixture.lines,[]),same=assembleViewV1(fixture.without.lines,[]);
 expect(view.lines).toEqual(fixture.view.lines);
 expect(view.digest).toBe(fixture.view.digest);
 expect(same.digest,"the machine without the overlay").toBe(view.digest);
 expect(fixture.view.digest).toBe(fixture.without.digest);
 expect(view.untracked,"only the paths outside the scratch are untracked").toBe(view.lines.filter(line=>line.startsWith("??")).length);
 expect(view.lines.some(line=>line.startsWith(" M ")&&line.includes("/proof/")),"a modified file of a proof folder is real").toBe(true);
});
