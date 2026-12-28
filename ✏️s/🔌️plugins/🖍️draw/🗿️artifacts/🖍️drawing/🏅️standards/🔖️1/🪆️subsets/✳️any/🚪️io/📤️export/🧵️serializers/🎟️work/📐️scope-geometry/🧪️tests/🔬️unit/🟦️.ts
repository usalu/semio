/** 🧪️ Scope geometry against hand-derived values and Python's `math` for the wedge corners. */
import {test,expect} from "bun:test";
import {effectSpread} from "@semio-tech/framework/pixels/compositing";
import fixture from "../🧫️fixtures/🔣️.json";
import {CONIC_WEDGES,apart,conicWedge,extend,hardOutline,place,reach,scaled,spread,unpainted} from "../../🟦️.ts";

test("scope geometry places, extends and measures",()=>{
 for(const row of fixture.place as any[])expect(place(row.matrix,row.point)).toEqual(row.expected);
 for(const row of fixture.extend as any[]){const bounds=unpainted();extend(bounds,row.matrix,row.segment,row.pad);expect(bounds).toEqual(row.expected);}
 for(const row of fixture.apart)expect(apart(row.a,row.b)).toBe(row.expected);
 for(const row of fixture.reach as any[])expect(reach(row.segment,0,0)).toBe(row.expected);
 expect(scaled(fixture.scaled.effect as any,fixture.scaled.k)).toEqual(fixture.scaled.expected as any);
 expect(spread(fixture.scaled.effect as any)).toBe(effectSpread(fixture.scaled.effect as any));
});
test("only an opaque unfaded unstroked outline clips hard",()=>{
 for(const row of fixture.hardOutline as any[]){const{color,strokeWidth,...node}=row.node,content={kind:"path",fill:{kind:"solid",color},stroke:strokeWidth===null?null:{width:strokeWidth}};expect(hardOutline({...node,content} as any,0),JSON.stringify(row.node)).toBe(row.expected);}
});
test("conic wedges turn once around the centre",()=>{
 const{center,angle,reach:radius,stops,wedges}=fixture.conic as any;
 for(const wanted of wedges){const got=conicWedge(center,angle,radius,wanted.part,stops,[0,1]);got.corners.flat().forEach((value,at)=>expect(Math.abs(value-wanted.corners.flat()[at])).toBeLessThan(fixture.tolerance));got.color.forEach((value,at)=>expect(Math.abs(value-wanted.color[at])).toBeLessThan(fixture.tolerance));}
 expect(CONIC_WEDGES).toBe(360);
});
