/** 🧪 Neutral asymmetric repeat/clamp coordinates and band coverage. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {MathUtils} from "three";
import {mixedRepeatBands} from "./ifc-texture-mixed-repeat-proof";
import vector from "./ifc-texture-mixed-repeat-cases.json";
import schema from "./ifc-texture-mixed-repeat-cases.schema.json";
test("mirrored axes, outside coordinates, and seams follow the independent modulo oracle",()=>{
 expect(new Ajv({strict:true}).validate(schema,vector)).toBe(true);
 for(const row of vector.cases){
  const [u,v]=row.uv,[w,h]=[vector.width,vector.height],repeat=(x:number,n:number)=>Math.floor(MathUtils.euclideanModulo(x,n)),clamp=(x:number,n:number)=>Math.min(n-1,Math.max(0,Math.floor(x)));
  const actual=row.axis==="s"?[repeat(u!,w),clamp(v!,h)]:[clamp(u!,w),repeat(v!,h)];expect(actual).toEqual(row.pixel);
 }
 const box={minU:-3,maxU:6,minV:-2,maxV:4};
 expect(mixedRepeatBands("s",box,3,2).map(b=>[b.y,b.y+b.height,b.edge])).toEqual([[-2,0,"first"],[0,2,"body"],[2,4,"last"]]);
 expect(mixedRepeatBands("t",box,3,2).map(b=>[b.x,b.x+b.width,b.edge])).toEqual([[-3,0,"first"],[0,3,"body"],[3,6,"last"]]);
 expect(()=>mixedRepeatBands("s",{...box,minU:-193},3,2)).toThrow("mixed-bounds");expect(()=>mixedRepeatBands("s",box,4096,4096)).toThrow("mixed-bounds");
 const unwrapped=(-.5+.5)/2,wrappedFirst=(MathUtils.euclideanModulo(-.5,3)+MathUtils.euclideanModulo(.5,3))/2;
 expect(unwrapped).toBe(0);expect(wrappedFirst).toBe(1.5);
});
