import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🫳️touch-plan.json" with { type:"json" };
import { touchPinchPlanV1, touchDragPlanV1 } from "./🫳️touch-plan.mjs";

test("mobile pinch maps bounded contacts and preserves Chrome touch sequencing",()=>{
 const events=touchPinchPlanV1(fixture.calibration.box,fixture);
 expect(events.map(event=>event.type)).toEqual(["touchStart","touchStart",...Array(fixture.steps).fill("touchMove"),"touchEnd"]);
 expect(events[0].touchPoints).toEqual(fixture.calibration.first.slice(0,1));
 expect(events[1].touchPoints).toEqual(fixture.calibration.first);
 expect(events.at(-2).touchPoints).toEqual(fixture.calibration.last);
 expect(events.at(-1).touchPoints).toEqual([]);
 using db=new Database(":memory:");
 db.exec("create table contacts (step integer, id integer, x real, y real)");
 const add=db.query("insert into contacts values (?,?,?,?)");
 events.slice(1,-1).forEach((event,step)=>event.touchPoints.forEach(point=>add.run(step,point.id,point.x,point.y)));
 const oracle=db.query("select min(n) as smallest,max(n) as largest from (select count(*) n from contacts group by step)").get() as {smallest:number;largest:number};
 expect(oracle).toEqual({smallest:2,largest:2});
 expect(()=>touchPinchPlanV1({x:0,y:0,width:0,height:1},fixture)).toThrow();
 expect(()=>touchPinchPlanV1(fixture.calibration.box,{...fixture,initial:[[0,0.5],[0.6,0.5]]})).toThrow();
});

test("post-pinch edit has one contact and traverses the drag fixture",()=>{
 const events=touchDragPlanV1(fixture.calibration.box,fixture.drag);
 expect(events.map(event=>event.type)).toEqual(["touchStart",...Array(fixture.drag.steps).fill("touchMove"),"touchEnd"]);
 expect(events[0].touchPoints).toEqual([fixture.drag.calibration.first]);
 expect(events.at(-2).touchPoints).toEqual([fixture.drag.calibration.last]);
 expect(events.at(-1).touchPoints).toEqual([]);
 using db=new Database(":memory:");db.exec("create table point (step integer, id integer)");
 const add=db.query("insert into point values (?, ?)");
 events.slice(0,-1).forEach((event,index)=>event.touchPoints.forEach(point=>add.run(index,point.id)));
 expect(db.query("select count(distinct id) as ids, count(*) as samples from point").get()).toEqual({ids:1,samples:fixture.drag.steps+1});
 expect(()=>touchDragPlanV1(fixture.calibration.box,{...fixture.drag,to:fixture.drag.from})).toThrow();
});
