import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../../../../../../../✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🖼️viewports/🧪️tests/🔬️unit/🧫️ceiling-preview.json";

test("the paper-space preview vector agrees with the SQLite projection",()=>{
 using db=new Database(":memory:");
 const point=db.query("select round(?1) + 5.0 + (?3 - ?5) * 1000.0 / ?7 as x, round(?2) + 5.0 + (?6 - ?4) * 1000.0 / ?7 as y");
 for(const state of [fixture.first,fixture.second]){
  const mapped=fixture.vertices.flatMap(([x,y])=>{
   const row=point.get(state.pointer[0]!,state.pointer[1]!,x!,y!,fixture.bounds[0],fixture.bounds[3],fixture.scale) as {x:number;y:number};
   return [row.x,row.y];
  });
  expect(mapped).toEqual(state.points);
  const annotation=point.get(state.pointer[0]!,state.pointer[1]!,fixture.annotation.anchor[0],fixture.annotation.anchor[1],fixture.bounds[0],fixture.bounds[3],fixture.scale) as {x:number;y:number};
  expect([annotation.x,annotation.y]).toEqual(state.annotation);
 }
});

test("the drag threshold and visible crop agree with the SQLite geometry oracle",()=>{
 using db=new Database(":memory:");
 const travelling=db.query("select ?1 * ?1 + ?2 * ?2 >= 4 * 0.5 * 4 * 0.5 as moved");
 expect(travelling.get(...fixture.drag.below)).toEqual({moved:0});
 expect(travelling.get(...fixture.drag.above)).toEqual({moved:1});
 const [x0,y0]=fixture.vertices[0]!,[x1,y1]=fixture.vertices[1]!;
 const [left,bottom,right,top]=fixture.drag.crop;
 const intervals=db.query("select max(0,1.0*(?1-?5)/(?7-?5),1.0*(?2-?6)/(?8-?6)) as start, min(1,1.0*(?3-?5)/(?7-?5),1.0*(?4-?6)/(?8-?6)) as end");
 const {start,end}=intervals.get(left!,bottom!,right!,top!,x0!,y0!,x1!,y1!) as {start:number;end:number};
 const project=db.query("select ?1 + (?2-?3) * 1000.0 / ?7 as x, ?4 + (?5-?6) * 1000.0 / ?7 as y");
 const path=[start,end].flatMap(fraction=>{
  const [x,y]=fixture.drag.publishedPosition;
  const point=project.get(x!,x0!+(x1!-x0!)*fraction,left!,y!,top!,y0!+(y1!-y0!)*fraction,fixture.scale) as {x:number;y:number};
  return [point.x,point.y];
 });
 expect(path).toEqual(fixture.drag.points);
});

test("a short visible anchor is kept when cropped paths spend the remaining projection budget", () => {
  using db = new Database(":memory:");
  const { outside, visible, crossing, limit } = fixture.projection;
  const rows = db.query(`WITH paths(name, order_in_view, projected, anchored) AS (VALUES
    ('outside-a', 0, ?1, 0), ('outside-b', 1, ?1, 0), ('visible', 2, ?2, 1), ('crossing', 3, ?3, 0))
    SELECT name, sum(projected) OVER (ORDER BY anchored DESC, order_in_view) <= ?4 AS retained
    FROM paths ORDER BY anchored DESC, order_in_view`).all(outside.points, visible.world.length, crossing.world.length, limit);
  expect(rows).toEqual([{ name: "visible", retained: 1 }, { name: "outside-a", retained: 1 }, { name: "outside-b", retained: 1 }, { name: "crossing", retained: 0 }]);
});
