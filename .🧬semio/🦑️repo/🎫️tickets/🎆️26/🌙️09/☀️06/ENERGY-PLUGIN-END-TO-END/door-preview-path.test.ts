import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {Vector3} from "three";
import law from "./door-preview-path.fixture.json" with {type:"json"};
import schema from "./door-preview-path.schema.json" with {type:"json"};
import whole from "./door-preview-whole.fixture.json" with {type:"json"};
type Edge={id:number,start:number[],end:number[]};const key=(p:number[])=>JSON.stringify(p),vec=(p:number[])=>new Vector3(p[0],p[1],p[2]);
function order(edges:Edge[],start:number){if(new Set(edges.map(e=>e.id)).size!==edges.length)return {refusal:"duplicate"};const first=edges.find(e=>e.id===start);if(!first)return {refusal:"gap"};let remaining=edges.filter(e=>e.id!==start),out=[first],end=first.end;while(key(end)!==key(first.start)){const next=remaining.filter(e=>key(e.start)===key(end));if(next.length===0)return {refusal:"gap"};if(next.length!==1)return {refusal:"branch"};out.push(next[0]);remaining=remaining.filter(e=>e.id!==next[0].id);end=next[0].end;if(out.length>edges.length)return {refusal:"branch"};}if(remaining.length)return {refusal:"branch"};return {ordered:out}}
const cross=(a:number[],b:number[],c:number[])=>(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
function crossing(edges:Edge[]){for(let i=0;i<edges.length;i++)for(let j=i+1;j<edges.length;j++){const a=edges[i],b=edges[j];if(key(a.to)===key(b.start)||key(b.to)===key(a.start))continue;const p=cross(a.start,a.end,b.start),q=cross(a.start,a.end,b.end),r=cross(b.start,b.end,a.start),s=cross(b.start,b.end,a.end);if(p*q<0&&r*s<0)return true;}return false;}
test("unordered 650 wall sources yield one connected typed layout",()=>{
 expect(new Ajv2020().compile(schema)(law)).toBe(true);const model=JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json","utf8"));const original=model.surfaces.filter((s:any)=>s.class==='ExteriorWall').map((s:any)=>({id:s.id,start:s.vertices_m[0],end:s.vertices_m[1]}));
 for(const c of law.cases){const extra='extra' in c?c.extra:[],available=[...original,...extra],edges=c.ids.map(id=>available.find((e:Edge)=>e.id===id)!);expect(edges.every(Boolean)).toBe(true);const got=order(edges,('start' in c?c.start:law.start));if('refusal' in c){if(c.refusal==='crossing'){expect(got.ordered).toBeDefined();expect(crossing(got.ordered!)).toBe(true);}else expect(got.refusal).toBe(c.refusal);continue;}expect(got.ordered!.map(e=>e.id)).toEqual(c.expected);let offset=0;for(const e of got.ordered!){const face=whole.faces.find(f=>f.host===e.id)!;expect(offset).toBeCloseTo(face.offset,10);expect(e.start).toEqual(face.ring[0]);expect(e.end).toEqual(face.ring[1]);offset+=vec(e.end).distanceTo(vec(e.start));}expect(offset).toBe(whole.totalWidth);}
 const patch=readFileSync(import.meta.dir+"/door-preview-path-draft.patch","utf8");expect(patch).toContain("self.end.is_some_and(|end| end != from)");expect(patch).toContain("if closed && edges < 3");expect(patch).toContain("ordered_650_wall_path_is_connected_closed_and_refuses_without_mutation");
});
