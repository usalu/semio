import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import clipping from "polygon-clipping";
import {ShapeUtils,Vector2,Vector3} from "three";
import law from "./door-preview-strip.fixture.json" with {type:"json"};
import schema from "./door-preview-strip.schema.json" with {type:"json"};
import joint from "./door-scene-joint.fixture.json" with {type:"json"};
const vec=(p:number[])=>new Vector3(p[0],p[1],p[2]),close=(r:number[][])=>[...r,r[0]];
const area=(r:number[][])=>Math.abs(ShapeUtils.area(r.map(p=>new Vector2(p[0],p[1]))));
const same=(a:number[][],b:number[][])=>{expect(a.length).toBe(b.length);for(let i=0;i<a.length;i++)for(let j=0;j<2;j++)expect(a[i][j]).toBeCloseTo(b[i][j],10)};
test("canonical 650 walls form a connected strip with distinct openings",()=>{
 expect(new Ajv2020().compile(schema)(law)).toBe(true);const path="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json",model=JSON.parse(readFileSync(path,"utf8"));let offset=0,previous:number[]|undefined;const faces:any[]=[],holes:any[]=[];
 for(const c of law.faces){expect(model.surfaces.find((s:any)=>s.id===c.host).vertices_m).toEqual(c.ring);if(previous)expect(previous).toEqual(c.ring[0]);expect(offset).toBeCloseTo(c.offset,10);const origin=vec(c.ring[0]),end=vec(c.ring[1]),normal=end.clone().sub(origin).cross(vec(c.ring[2]).sub(origin)).normalize(),u=new Vector3(0,0,1).cross(normal).normalize(),v=normal.clone().cross(u);const project=(ring:number[][])=>ring.map(p=>{const relative=vec(p).sub(origin);return [relative.dot(u)+offset,-relative.dot(v)]});same(project(c.ring),c.expected);for(const row of c.openings){same(project(row.ring),row.expected);holes.push([close(row.expected)]);if(row.family==='door')expect(row.ring).toEqual(joint.door_ring);else expect(row.ring).toEqual(joint.windows.find(w=>w.id===row.id)!.ring.map(p=>[p[0],0,p[2]]));}faces.push([close(c.expected)]);offset+=end.distanceTo(origin);previous=c.ring[1];}
 expect(previous).toEqual(law.faces[0].ring[0]);expect(offset).toBe(law.totalWidth);expect(law.faces.map(c=>c.host)).toEqual([40,41,42,43]);expect(model.surfaces.filter((s:any)=>!law.faces.some(f=>f.host===s.id)).map((s:any)=>s.id)).toEqual([44,45]);
 const united=clipping.union(faces[0],...faces.slice(1));expect(united.length).toBe(1);const sum=(polys:number[][][][])=>polys.reduce((n,p)=>n+area(p[0])-p.slice(1).reduce((a,r)=>a+area(r),0),0);expect(sum(united)).toBeCloseTo(75.6,10);const remaining=clipping.difference(united,...holes);expect(sum(remaining)).toBeCloseTo(61.6,10);expect(area(law.faces[1].openings[0].expected)).toBe(2);
 const patch=readFileSync(import.meta.dir+"/door-preview-strip-draft.patch","utf8");expect(patch).toContain("self.svg_point(point)?");expect(patch).toContain("canonical_650_connected_wall_strip_preserves_openings");expect(patch).toContain("f64::INFINITY");
});
