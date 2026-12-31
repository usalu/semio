import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import clipping from "polygon-clipping";
import {Vector2,Vector3,ShapeUtils} from "three";
import law from "./door-preview-face.fixture.json" with {type:"json"};
import schema from "./door-preview-face.schema.json" with {type:"json"};
const vec=(p:number[])=>new Vector3(p[0],p[1],p[2]),close=(r:number[][])=>[...r,r[0]];
const area=(r:number[][])=>Math.abs(ShapeUtils.area(r.map(p=>new Vector2(p[0],p[1]))));
test("paid host frame projection preserves south windows and exposes east door",()=>{
 expect(new Ajv2020().compile(schema)(law)).toBe(true);
 const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json",model=JSON.parse(readFileSync(base,"utf8"));const joint=JSON.parse(readFileSync(import.meta.dir+"/door-scene-joint.fixture.json","utf8"));for(const c of law.cases)expect(c.ring).toEqual(model.surfaces.find((s:any)=>s.id===c.host).vertices_m);expect(law.cases[1].openings[0].ring).toEqual(joint.door_ring);for(let i=0;i<2;i++)expect(law.cases[0].openings[i].ring).toEqual(joint.windows[i].ring.map((v:number[])=>[v[0],0,v[2]]));
 for(const c of law.cases){const origin=vec(c.ring[0]),normal=vec(c.ring[1]).sub(origin).cross(vec(c.ring[2]).sub(origin)).normalize(),u=new Vector3(0,0,1).cross(normal).normalize(),v=normal.clone().cross(u);const project=(ring:number[][])=>ring.map(p=>{const relative=vec(p).sub(origin);return [relative.dot(u),-relative.dot(v)]});
 const check=(actual:number[][],expected:number[][])=>{expect(actual.length).toBe(expected.length);for(let i=0;i<actual.length;i++)for(let j=0;j<2;j++)expect(actual[i][j]).toBeCloseTo(expected[i][j],10)};check(project(c.ring),c.expected);for(const row of c.openings)check(project(row.ring),row.expected);
 const holes=c.openings.map(row=>[close(row.expected)]);const result=clipping.difference([close(c.expected)],...holes);const net=result.reduce((a,p)=>a+area(p[0])-p.slice(1).reduce((b,h)=>b+area(h),0),0);expect(net).toBeCloseTo(c.area,10);expect(area(c.expected)).toBeGreaterThan(0);
 if(c.host===40){for(const row of c.openings)check(project(row.ring),row.ring.map(p=>[p[0],-p[2]]));}else{expect(area(c.ring.map(p=>[p[0],-p[2]]))).toBe(0);expect(area(c.openings[0].expected)).toBe(2);}
 }
 const patch=readFileSync(import.meta.dir+"/door-preview-face-draft.patch","utf8");expect(patch).toContain("self.frame()?.flat(point)");expect(patch).toContain("fn canonical_650_face_preview_preserves_windows_and_threshold_door()");expect(patch).toContain("assert!(work.svg_point([f64::NAN, 0.0, 0.0]).is_none())");
});
