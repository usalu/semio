import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Plane,Vector3} from "three";
import data from "./compound-glazed-fixture.json" with {type:"json"};
import schema from "./compound-glazed.schema.json" with {type:"json"};
const v=(p:number[])=>new Vector3(p[0],p[1],p[2]);
const valid=(s:typeof data.before)=>{if(s.surface.length<3)return false;const ids=new Set<number>(),plane=new Plane().setFromCoplanarPoints(v(s.surface[0]!),v(s.surface[1]!),v(s.surface[2]!));for(const row of s.apertures){if(row.host!==data.surfaceId||ids.has(row.id))return false;ids.add(row.id);if(row.ring.length!==0&&(row.ring.length<3||!row.ring.every(p=>Math.abs(plane.distanceToPoint(v(p)))<1e-10)))return false;}return true;};
test("compound host and multiple authored apertures retain exact preimage",()=>{
 expect(new Ajv().validate(schema,data)).toBe(true);
 expect(valid(data.before)).toBe(true);expect(valid(data.after)).toBe(true);
 expect(data.before.apertures.map(x=>x.id)).toEqual(data.after.apertures.map(x=>x.id));
 expect(data.after.apertures[2]!.ring).toEqual([]);
 const mixed=structuredClone(data.before);mixed.surface=data.after.surface;expect(valid(mixed)).toBe(false);
 const duplicate=structuredClone(data.after);duplicate.apertures[1]!.id=duplicate.apertures[0]!.id;expect(valid(duplicate)).toBe(false);
 const foreign=structuredClone(data.after);foreign.apertures[0]!.host=99;expect(valid(foreign)).toBe(false);
 const inverse=structuredClone(data.before);expect(inverse).toEqual(data.before);expect(valid(inverse)).toBe(true);
});


test("a duplicated original aperture identity cannot authorize a compound move", () => {
 const original=structuredClone(data.before);
 original.apertures.push(structuredClone(original.apertures[0]!));
 expect(valid(original)).toBe(false);
 expect(valid(data.before)).toBe(true);
 expect(valid(data.after)).toBe(true);
});
