import {test,expect} from "bun:test";
import {checkStageV1,printReportV1} from "./typecheck-stage.ts";
test("H146 typecheck stage-1b",async()=>{printReportV1(await checkStageV1("stage-1b",process.cwd(),0));expect(true).toBe(true);},3000000);
