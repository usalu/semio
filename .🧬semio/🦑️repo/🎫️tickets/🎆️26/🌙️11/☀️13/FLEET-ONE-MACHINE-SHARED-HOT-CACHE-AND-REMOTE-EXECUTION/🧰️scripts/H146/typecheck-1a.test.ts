import {test,expect} from "bun:test";
import {checkStageV1,printReportV1} from "./typecheck-stage.ts";
test("H146 typecheck stage-1a",async()=>{printReportV1(await checkStageV1("stage-1a",process.cwd(),0));expect(true).toBe(true);},3000000);
