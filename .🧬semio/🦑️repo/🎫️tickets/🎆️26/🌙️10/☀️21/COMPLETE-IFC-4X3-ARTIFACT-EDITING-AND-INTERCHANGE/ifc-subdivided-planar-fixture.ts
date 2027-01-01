/** 🧰 Authors an extra topological vertex on a shared straight IFC edge. */
import assert from "node:assert/strict";
import {makePlanarLineFixture} from "./ifc-planar-line-fixture.ts";

export async function makeSubdividedPlanarFixture(){
 const source=await makePlanarLineFixture();
 let next=source;
 const change=(before:string,after:string)=>{
  assert.equal(next.split(before).length,2,before);
  next=next.replace(before,()=>after);
 };
 change("#2800=IFCEDGECURVE(#2750,#2752,#2801,.F.);",`#2800=IFCEDGECURVE(#2750,#3201,#2801,.F.);
#3200=IFCCARTESIANPOINT((0.,3.,0.));
#3201=IFCVERTEXPOINT(#3200);
#3202=IFCEDGECURVE(#3201,#2752,#2801,.F.);
#3203=IFCORIENTEDEDGE(*,*,#3202,.T.);
#3204=IFCORIENTEDEDGE(*,*,#3202,.F.);`);
 change("#2856=IFCEDGELOOP((#2850,#2851,#2852));","#2856=IFCEDGELOOP((#2850,#3203,#2851,#2852));");
 change("#2888=IFCEDGELOOP((#2882,#2883,#2884));","#2888=IFCEDGELOOP((#2882,#2883,#3204,#2884));");
 return next;
}
