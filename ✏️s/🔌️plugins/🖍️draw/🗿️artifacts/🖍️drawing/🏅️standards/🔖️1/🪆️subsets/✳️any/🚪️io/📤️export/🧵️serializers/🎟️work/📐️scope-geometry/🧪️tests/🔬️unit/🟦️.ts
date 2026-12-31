/** 🧪️ Scope geometry against hand-derived values and Python's `math` for the wedge corners. */
import {test,expect} from "bun:test";
import {validateExtent} from "@semio-tech/framework/pixels/editing";
import {effectSpread,type CompositeEffect} from "@semio-tech/framework/pixels/compositing";
import fixture from "../🧫️fixtures/🔣️.json";
import {CONIC_WEDGES,ConicPathReach,PaintPathCursor,addEffectInsets,effectRasterExtent,type EffectInsets,apart,conicWedge,hardOutline,place,scaled,spread,unpainted} from "../../🟦️.ts";

test("scope geometry places, extends and measures",()=>{
 for(const row of fixture.place as any[])expect(place(row.matrix,row.point)).toEqual(row.expected);
 for(const row of fixture.extend as any[]){const bounds=unpainted();new PaintPathCursor().extend(bounds,row.matrix,row.segment,row.pad);expect(bounds).toEqual(row.expected);}
 for(const row of fixture.apart)expect(apart(row.a,row.b)).toBe(row.expected);
 for(const row of fixture.reach as any[])expect(new ConicPathReach().include(row.segment,0,0)).toBe(row.expected);
 expect(scaled(fixture.scaled.effect as any,fixture.scaled.k)).toEqual(fixture.scaled.expected as any);
 expect(spread(fixture.scaled.effect as any)).toBe(effectSpread(fixture.scaled.effect as any));
});
test("only an opaque unfaded unstroked outline clips hard",()=>{
 for(const row of fixture.hardOutline as any[]){const{color,strokeWidth,...node}=row.node,content={kind:"path",fill:{kind:"solid",color},stroke:strokeWidth===null?null:{width:strokeWidth}};expect(hardOutline({...node,content} as any,0),JSON.stringify(row.node)).toBe(row.expected);}
});
test("conic reach follows a closed subpath through radius correction",()=>{
 const path = new ConicPathReach();
 for(const row of fixture.conicReachPath) expect(path.include(row.segment as Parameters<ConicPathReach["include"]>[0],0,0)).toBeCloseTo(row.expected,9);
 path.reset();
 const arc = fixture.conicReachPath.at(-1)!;
 expect(path.include(arc.segment as Parameters<ConicPathReach["include"]>[0],0,0)).toBe(20);
});
test("path bounds contain the corrected sweep under an affine transform",()=>{
 const bounds=unpainted(),path=new PaintPathCursor(),row=fixture.correctedBounds;
 for(const {segment} of fixture.conicReachPath)path.extend(bounds,row.matrix as Parameters<PaintPathCursor["extend"]>[1],segment as Parameters<PaintPathCursor["extend"]>[2],row.padding);
 bounds.forEach((value,i)=>expect(value).toBeCloseTo(row.expected[i]!,9));
});
test("conic wedges turn once around the centre",()=>{
 const{center,angle,reach:radius,stops,wedges}=fixture.conic as any;
 for(const wanted of wedges){const got=conicWedge(center,angle,radius,wanted.part,stops,[0,1]);got.corners.flat().forEach((value,at)=>expect(Math.abs(value-wanted.corners.flat()[at])).toBeLessThan(fixture.tolerance));got.color.forEach((value,at)=>expect(Math.abs(value-wanted.color[at])).toBeLessThan(fixture.tolerance));}
 expect(CONIC_WEDGES).toBe(360);
});

test("directional reach accumulates shadows on opposite sides",()=>{
 const bounds: EffectInsets=[0,0,0,0];
 for(const row of fixture.directionalEffects.stack) addEffectInsets(bounds,row as CompositeEffect);
 expect(bounds).toEqual(fixture.directionalEffects.expected);
});

test("downsampled effect rasters preserve their rounding halo within the pixel cap",()=>{
 const {full,reduced}=fixture.effectRaster;
 expect(effectRasterExtent(full.bounds,full.page as EffectInsets,2,full.limit,2)).toEqual({origin:full.origin,width:full.extent[0],height:full.extent[1],scale:2});
 const data=effectRasterExtent(reduced.bounds,reduced.page as EffectInsets,2,reduced.limit,reduced.effects)!;
 expect(data.scale).toBeLessThan(1);
 expect(data.width*data.height).toBeLessThanOrEqual(reduced.limit);
 expect(data.origin[0]+2*reduced.effects).toBeLessThanOrEqual(Math.floor(reduced.bounds[0]!*data.scale));
 expect(data.origin[0]+data.width-2*reduced.effects).toBeGreaterThanOrEqual(Math.ceil(reduced.bounds[2]!*data.scale));
});

test("a thin effect raster respects the child image side limit",()=>{
 const row=fixture.effectRaster.thin;
 const data=effectRasterExtent(row.bounds,row.page as EffectInsets,2,row.limit,1)!;
 expect(data.width).toBeLessThanOrEqual(row.maxSide);
 expect(data.height).toBeLessThanOrEqual(row.maxSide);
 expect(data.width*data.height).toBeLessThanOrEqual(row.limit);
 expect(data.scale).toBeGreaterThan(1.6);
});

test("effect raster sizing includes the sample halo in the child budget",()=>{
 const row=fixture.effectRaster.deepHalo;
 const data=effectRasterExtent(row.bounds,row.page as EffectInsets,2,row.limit,row.effects,row.halo)!;
 const halo=2*(Math.ceil(row.halo*data.scale)+3*row.effects);
 expect(data.scale).toBeLessThan(2);
 expect(()=>validateExtent(data.width+halo,data.height+halo)).not.toThrow();
 expect(data.width*data.height).toBeLessThanOrEqual(row.limit);
});
