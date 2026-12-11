/** 🎯️ Contract: `repo show targets <project>` reads exactly the owner selection `repo show project <project>` reads, so it names the targets of that project and nothing else; without a project it stays the whole catalogue.
 * @see ../../🟦️.ts `buildInvocationGraphSelectionV1` */
import {expect,test} from "bun:test";
import {buildInvocationGraphSelectionV1} from "../../🟦️.ts";

test("show targets names one project exactly like show project, and stays whole without a project",()=>{
 expect(buildInvocationGraphSelectionV1(["show","targets","@scope/name"])).toEqual(buildInvocationGraphSelectionV1(["show","project","@scope/name"]));
 expect(buildInvocationGraphSelectionV1(["show","targets","@scope/name"]).kind).toBe("owners");
 expect(buildInvocationGraphSelectionV1(["show","targets"]).kind).toBe("all");
 expect(buildInvocationGraphSelectionV1(["show","targets","--json"]).kind).toBe("all");
 expect(buildInvocationGraphSelectionV1(["show","projects"]).kind).toBe("all");
});
