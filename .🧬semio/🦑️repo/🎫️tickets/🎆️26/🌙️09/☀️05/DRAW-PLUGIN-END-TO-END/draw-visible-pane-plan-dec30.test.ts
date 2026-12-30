import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./draw-visible-pane-plan-dec30.json" with {type:"json"};
import {visiblePanePlanV1} from "./draw-visible-pane-plan-dec30.mjs";

test("offscreen and return pans use the fixed zoom and remain inside the canvas",()=>{
 const {box,markerHeight,expectedAway,expectedReturn,returnSteps}=fixture.calibration,plan=visiblePanePlanV1(box,markerHeight,fixture);
 expect(fixture.initialDpr*plan.zoom).toBeLessThan(0.5);expect(markerHeight).toBe(128*plan.zoom);
 expect(plan.away).toBeCloseTo(expectedAway,6);expect(plan.distance).toBeCloseTo(expectedReturn,6);expect(plan.reveal).toHaveLength(returnSteps);
 using db=new Database(":memory:");db.exec("create table pans (delta real)");for(const step of plan.reveal)db.run("insert into pans values (?)",[step.to[1]-step.from[1]]);
 const result=db.query("select sum(delta) as total, max(abs(delta)) as largest from pans").get() as {total:number;largest:number};
 expect(result.total).toBeCloseTo(expectedReturn,6);expect(result.largest).toBeLessThan(box.height/2-fixture.edgeCss+1);
 expect(()=>visiblePanePlanV1({...box,height:10},markerHeight,fixture)).toThrow();
});
