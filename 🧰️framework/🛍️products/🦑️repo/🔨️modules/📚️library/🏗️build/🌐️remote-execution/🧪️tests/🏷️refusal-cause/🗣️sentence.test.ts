/** 🗣️ Law by behaviour alone, so the same bytes are red on a text without the rule: a machine that refused a gate job is named with its cause, and a report that names causes is accepted.
 * @see ../../🗓️scheduler/⚖️placement/🟦️.ts `placementNeedWhyV1` */
import {expect,test} from "bun:test";
import {requireRemoteExecutionShapeV1} from "../../🟦️.ts";
import {placementNeedWhyV1,RemoteExecutionLoadTableV1} from "../../🗓️scheduler/⚖️placement/🟦️.ts";
import fixture from "./🔣️.json";

test("the sentence about a machine that refused a gate job names the cause it gave",()=>{
 const table=new RemoteExecutionLoadTableV1(60_000,()=>0);table.accept(fixture.report as never);
 (table.refuseGate as (origin:string,cause:string)=>void).call(table,fixture.report.origin,"swap-activity");
 expect(placementNeedWhyV1({committedMegabytes:0},table.get(fixture.report.origin),"test-file")).toContain("swap-activity");
});
test("a report that names what withholds the machine is accepted",()=>{
 const named=fixture.accepted.find(row=>row.expected&&row.withheld!==null)!;
 expect(()=>requireRemoteExecutionShapeV1("LoadReport",{...fixture.report,need:{...fixture.report.need,withheld:named.withheld}},"Closed load report required")).not.toThrow();
});
