import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020";
import {Vector3, Plane, Line3, Triangle, Box3} from "three";
import vectors from "./ifc-section-focus-cases.json";
import schema from "./ifc-section-focus.schema.json";

type Point=[number,number,number];
function oracle(row: typeof vectors[number]) {
 const a=row.plane.axis==="x"?0:row.plane.axis==="y"?1:2,sign=row.plane.side==="positive"?1:-1;
 const normal=new Vector3();normal.setComponent(a,sign);const plane=new Plane(normal,-sign*row.plane.offset),box=new Box3();let found=false;
 for(let i=0;i<row.indices.length;i+=3){
  const points=row.indices.slice(i,i+3).map(index=>new Vector3().fromArray(row.vertices[index]!));const polygon:Vector3[]=[];let previous=points[2]!;
  for(const current of points){const prior=plane.distanceToPoint(previous),next=plane.distanceToPoint(current);
   if(next>=0){if(prior<0&&next>0)polygon.push(plane.intersectLine(new Line3(previous,current),new Vector3())!);polygon.push(current);}
   else if(prior>0)polygon.push(plane.intersectLine(new Line3(previous,current),new Vector3())!);previous=current;
  }
  for(let j=1;j+1<polygon.length;j++){const triangle=new Triangle(polygon[0]!,polygon[j]!,polygon[j+1]!);if(triangle.getArea()>0){found=true;box.expandByPoint(triangle.a);box.expandByPoint(triangle.b);box.expandByPoint(triangle.c);}}
 }
 return found?{min:box.min.toArray(),max:box.max.toArray()}:undefined;
}
function equal(actual:any, expected:any){if(!expected){expect(actual).toBeUndefined();return;}expect(actual).toBeDefined();for(const key of ["min","max"])for(let i=0;i<3;i++)expect(actual[key][i]).toBeCloseTo(expected[key][i],10);}
test("neutral vectors validate",()=>expect(new Ajv({strict:true}).compile(schema)(vectors)).toBe(true));
for(const row of vectors){
 test(`${row.name}: independent Three.js oracle`,()=>equal(oracle(row),row.bounds));
 test(`${row.name}: selected retained triangles`,async()=>{
  const {sectionSelectionBounds}=await import("./ifc-section-focus-core.ts");
  const mesh={entityId:7n,productId:7n,positions:row.vertices as Point[],indices:row.indices};
  equal(await sectionSelectionBounds([mesh],"7",row.plane as any,async()=>{}),oracle(row));
 });
}

test("other products do not contribute",async()=>{
 const {sectionSelectionBounds}=await import("./ifc-section-focus-core.ts");const row=vectors[1]!;
 const mesh={entityId:8n,productId:8n,positions:row.vertices as Point[],indices:row.indices};
 expect(await sectionSelectionBounds([mesh],"7",row.plane as any,async()=>{})).toBeUndefined();
});
test("large scans yield and abort before publishing bounds",async()=>{
 const {sectionSelectionBounds}=await import("./ifc-section-focus-core.ts");const row=vectors[1]!;
 const mesh={entityId:7n,productId:7n,positions:row.vertices as Point[],indices:Array(200).fill(row.indices).flat()};
 const controller=new AbortController();let turns=0,work=0;
 await expect(sectionSelectionBounds([mesh],"7",row.plane as any,async()=>{turns++;controller.abort();},controller.signal,n=>work=n)).rejects.toThrow();
 expect(turns).toBe(1);expect(work).toBe(256);
});

test("rounded browser endpoints preserve exact bounds without moving interior values",async()=>{
 const cases=(await import("./ifc-section-focus-endpoint-cases.json")).default;
 const schema=(await import("./ifc-section-focus-endpoint.schema.json")).default;
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);
 const {sectionFocusOffset}=await import("./ifc-section-focus-offset.ts");
 for(const row of cases)expect(sectionFocusOffset(row.value,row.min,row.max)).toBe(row.expected);
});
