import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {Box3,Vector3} from "three";
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/",load=(p:string)=>JSON.parse(readFileSync(base+"🧪️tests/🔬️unit/"+p,"utf8"));
test("drawn rings alone determine the neutral preview view box",()=>{
 const fixture=load("preview-bounds.json"),schema=load("preview-bounds.schema.json");expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 for(const c of fixture.cases){const box=new Box3();for(const ring of [fixture.host,c.window])if(ring.length>=2)for(const p of ring)box.expandByPoint(new Vector3(p[0],-p[2],0));const side=Math.max(box.max.x-box.min.x,box.max.y-box.min.y,.01)*1.1;const out=[(box.min.x+box.max.x-side)/2,(box.min.y+box.max.y-side)/2,side,side];for(let i=0;i<4;i++)expect(out[i]).toBeCloseTo(c.viewBox[i],10);}
 const source=readFileSync(base+"🦀️.rs","utf8");expect(source).toContain("if ring.len() >= 2 { self.bounds = Some(match self.bounds");
});
