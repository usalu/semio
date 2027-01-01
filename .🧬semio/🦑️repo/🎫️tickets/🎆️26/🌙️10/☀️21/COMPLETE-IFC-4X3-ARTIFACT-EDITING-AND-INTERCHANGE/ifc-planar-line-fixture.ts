/** 📐 Authors a mixed-axis planar IFC shell with six infinite line edge geometries. */
import {makePlanarConvexFixture} from "./ifc-planar-convex-solid-fixture.ts";
import shape from "./ifc-planar-convex-solid.json";

const cart=(parts:number[])=>"("+parts.map(value=>value+".").join(",")+")";

export async function makePlanarLineFixture(){
 const source=await makePlanarConvexFixture();
 return source.replace(/^#(28\d\d)=IFCPOLYLINE\(\(#270([0-3]),#270([0-3])\)\);$/gmu,(_line,id:string,lo:string,hi:string)=>{
  const slot=(Number(id)-2801)/2,direction=3100+slot*3,magnitude=direction+1,origin=direction+2;
  const a=shape.points[Number(lo)]!,b=shape.points[Number(hi)]!;
  const delta=b.map((value,i)=>value-a[i]!);
  const orient=delta.map(value=>slot===0?-value:value);
  return [
   `#${id}=IFCLINE(#${origin},#${magnitude});`,
   `#${direction}=IFCDIRECTION(${cart(orient)});`,
   `#${magnitude}=IFCVECTOR(#${direction},2.5);`,
   `#${origin}=IFCCARTESIANPOINT(${cart(a.map((value,i)=>value+delta[i]!*2))});`,
  ].join("\n");
 }).replace("#2800=IFCEDGECURVE(#2750,#2752,#2801,.T.);","#2800=IFCEDGECURVE(#2750,#2752,#2801,.F.);")
 .replace("#2860=IFCAXIS2PLACEMENT3D(#2700,#2858,#2859);","#2860=IFCAXIS2PLACEMENT3D(#2700,$,$);")
 .replace("#2862=IFCADVANCEDFACE((#2857),#2861,.T.);","#2862=IFCADVANCEDFACE((#2857),#2861,.F.);")
 .replace("#2875=IFCDIRECTION((4.,0.,0.));","#2875=IFCDIRECTION((4.,12.,0.));");
}
