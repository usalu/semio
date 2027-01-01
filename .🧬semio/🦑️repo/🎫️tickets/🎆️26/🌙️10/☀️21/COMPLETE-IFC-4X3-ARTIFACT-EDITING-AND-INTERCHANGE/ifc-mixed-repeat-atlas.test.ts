/** 🧪 Checks a one-pattern clamp atlas against independent normalized UV addressing. */
import Ajv from "ajv";
import {expect,test} from "bun:test";
import {ClampToEdgeWrapping,RepeatWrapping,Texture,Vector2} from "three";
import schema from "./ifc-texture-mixed-canvas-case.schema.json";
import vector from "./ifc-texture-mixed-canvas-case.json";
import {buildMixedRepeatAtlas,type MixedRepeatAtlas} from "./ifc-mixed-repeat-atlas.ts";

const pixels=Uint8Array.from(vector.pixels.flat()),[minU,maxU,minV,maxV]=vector.bounds as [number,number,number,number];
const bounds={minU,maxU,minV,maxV};
const get=(atlas:MixedRepeatAtlas,u:number,v:number)=>{
 const repeat=(value:number,size:number)=>((Math.floor(value)%size)+size)%size;
 const x=atlas.axis==="s"?repeat(u,atlas.width):Math.floor(u-atlas.offsetU);
 const y=atlas.axis==="t"?repeat(v,atlas.height):Math.floor(v-atlas.offsetV);
 return [...atlas.rgba.slice((y*atlas.width+x)*4,(y*atlas.width+x)*4+4)];
};
const finish=(work:ReturnType<typeof buildMixedRepeatAtlas>)=>{
 let next=work.next();
 while(!next.done)next=work.next();
 return next.value;
};

test("a single padded atlas resolves both signed mixed axes without a band boundary",()=>{
 expect(new Ajv({strict:true}).validate(schema,vector)).toBe(true);
 for(const axis of ["s","t"] as const){
  const atlas=finish(buildMixedRepeatAtlas(axis,bounds,vector.width,vector.height,pixels))!;
  const target=new Texture();
  target.wrapS=axis==="s"?RepeatWrapping:ClampToEdgeWrapping;
  target.wrapT=axis==="t"?RepeatWrapping:ClampToEdgeWrapping;
  target.flipY=false;
  for(let u=minU+.173;u<maxU;u+=.47)for(let v=minV+.137;v<maxV;v+=.43){
   const actual=get(atlas,u,v),expected=target.transformUv(new Vector2(u/vector.width,v/vector.height));
   const x=Math.min(vector.width-1,Math.floor(expected.x*vector.width));
   const y=Math.min(vector.height-1,Math.floor(expected.y*vector.height));
   expect(actual).toEqual(vector.pixels[x+y*vector.width]!);
  }
  expect(atlas.axis).toBe(axis);
  expect(axis==="s"?atlas.width:atlas.height).toBe(axis==="s"?vector.width:vector.height);
 }
});

test("period stays native, explicit allocation budget refuses and cancellation stops rows",()=>{
 const tiny=finish(buildMixedRepeatAtlas("s",bounds,vector.width,vector.height,pixels,{maxTexels:16}));
 expect(tiny).toBeUndefined();
 expect(()=>finish(buildMixedRepeatAtlas("s",bounds,vector.width,vector.height,pixels.subarray(1)))).toThrow();
 expect(()=>finish(buildMixedRepeatAtlas("s",{...bounds,maxV:Infinity},vector.width,vector.height,pixels))).toThrow();
 const cancel=new AbortController(),work=buildMixedRepeatAtlas("s",bounds,vector.width,vector.height,pixels,{signal:cancel.signal,rows:1});
 expect(work.next()).toEqual({done:false,value:{completed:1,total:11}});
 cancel.abort();
 expect(()=>work.next()).toThrow();
});
