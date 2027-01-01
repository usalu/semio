/** 🧪 Compares shared-edge raster coverage and mixed wrap against independent Three.js interpolation. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Triangle,Vector3} from "three";
import schema from "./ifc-mixed-sample-raster.schema.json";
import example from "./ifc-mixed-sample-raster-case.json";
import {rasterizeMixedSamples,type MixedSampleScene} from "./ifc-mixed-sample-raster.ts";

const scene=example as unknown as MixedSampleScene;
const complete=(generator:ReturnType<typeof rasterizeMixedSamples>)=>{
 let result=generator.next();
 while(!result.done)result=generator.next();
 return result.value;
};

function oracle(scene:MixedSampleScene,surfacePair:boolean):Uint8ClampedArray{
 const output=new Uint8ClampedArray(scene.width*scene.height*4),image=scene.image;
 const layers=scene.layers.map(({axis,vertices})=>({
  axis,vertices,points:vertices.map(([x,y])=>new Vector3(x,y,0)) as [Vector3,Vector3,Vector3],
 }));
 for(let y=0;y<scene.height;y++)for(let x=0;x<scene.width;x++){
  const sums=[0,0,0,0],offset=(y*scene.width+x)*4;
  for(const dy of [0.25,0.75])for(const dx of [0.25,0.75]){
   const dst=[0,0,0,0],point=new Vector3(x+dx,y+dy,0);
   for(const {axis,vertices,points} of layers){
    const weights=Triangle.getBarycoord(point,...points,new Vector3());
    if(!weights||weights.toArray().some(w=>w<0))continue;
    const [u,v]=[2,3].map(channel=>Math.floor(weights.dot(new Vector3(vertices[0][channel],vertices[1][channel],vertices[2][channel]))));
    const wrapped=(n:number,size:number)=>((n%size)+size)%size;
    const clamped=(n:number,size:number)=>Math.max(0,Math.min(size-1,n));
    const i=axis==="s"?wrapped(u!,image.width):clamped(u!,image.width),j=axis==="t"?wrapped(v!,image.height):clamped(v!,image.height);
    const start=(j*image.width+i)*4,alpha=image.rgba[start+3]!/255;
    for(let k=0;k<3;k++)dst[k]=image.rgba[start+k]!*alpha+dst[k]!*(1-alpha);
    dst[3]=alpha+dst[3]!*(1-alpha);
    if(surfacePair)break;
   }
   for(let k=0;k<4;k++)sums[k]=sums[k]!+dst[k]!;
  }
  if(sums[3]!>0)for(let k=0;k<3;k++)output[offset+k]=sums[k]!/sums[3]!;
  output[offset+3]=255*sums[3]!/4;
 }
 return output;
}
const texel=(target:Uint8ClampedArray,x:number,y:number)=>[...target.slice((y*scene.width+x)*4,(y*scene.width+x)*4+4)];

test("one sample belongs to one shared-edge triangle, including transparent texels",()=>{
 expect(new Ajv({strict:true}).validate(schema,example)).toBe(true);
 for(const axis of ["s","t"] as const){
  const candidate={...scene,layers:scene.layers.map(row=>({...row,axis}))};
  const output=complete(rasterizeMixedSamples(candidate));
  expect(output).toEqual(oracle(candidate,true));
  const reversed={...candidate,layers:candidate.layers.toReversed().map(row=>({...row,vertices:[row.vertices[0],row.vertices[2],row.vertices[1]] as const}))};
  expect(complete(rasterizeMixedSamples(reversed))).toEqual(output);
  expect(texel(output,2,2)).toEqual([255,0,0,255]);
  expect(texel(output,4,4)).toEqual([255,255,0,128]);
 }
 expect(texel(complete(rasterizeMixedSamples(scene)),0,0)).toEqual([0,0,0,0]);
});

test("overlapping ordered surfaces composite per sample before one resolve",()=>{
 const vertices=[[0,0,-0.5,-0.5],[8.125,0,2.5,-0.5],[0,8.125,-0.5,2.5]] as const;
 const other=[[0,0,0.75,0.75],[8.125,0,1.75,0.75],[0,8.125,0.75,1.75]] as const;
 const candidate={...scene,layers:[{axis:"s",vertices},{axis:"t",vertices:other}]} as const;
 const normal=complete(rasterizeMixedSamples(candidate));
 expect(normal).toEqual(oracle(candidate,false));
 const reversed={...candidate,layers:candidate.layers.toReversed()};
 expect(complete(rasterizeMixedSamples(reversed))).toEqual(oracle(reversed,false));
 expect(normal).not.toEqual(complete(rasterizeMixedSamples(reversed)));
});

test("invalid inputs and cancellation stop before a bitmap is exposed",()=>{
 expect(()=>complete(rasterizeMixedSamples({...scene,width:0}))).toThrow();
 expect(()=>complete(rasterizeMixedSamples({...scene,layers:[{axis:"s",vertices:[[0,0,0,0],[1,1,1,1],[2,2,2,2]]}]}))).toThrow();
 expect(()=>complete(rasterizeMixedSamples({...scene,image:{...scene.image,rgba:[0]}}))).toThrow();
 const cancel=new AbortController(),frame=rasterizeMixedSamples(scene,cancel.signal);
 expect(frame.next().done).toBe(false);
 cancel.abort();
 expect(()=>frame.next()).toThrow();
});

test("each yielded row retains a private frame and image generation",()=>{
 const copy=structuredClone(example),frame=rasterizeMixedSamples(copy as unknown as MixedSampleScene);
 expect(frame.next().done).toBe(false);
 copy.image.rgba.fill(255);
 copy.image.width=1;
 copy.layers[1]!.vertices[2]![0]=Infinity;
 expect(complete(frame)).toEqual(complete(rasterizeMixedSamples(scene)));
});

test("an intentional UV island boundary never punches a shared-edge coverage hole",()=>{
 const layers=scene.layers.map((layer,index)=>({...layer,
  vertices:layer.vertices.map(([x,y])=>[x,y,0.5,index+0.5] as const) as unknown as typeof layer.vertices,
 }));
 const output=complete(rasterizeMixedSamples({...scene,layers}));
 expect(texel(output,2,2)).toEqual([191,0,64,255]);
 expect(texel(output,6,2)).toEqual([255,0,0,255]);
 expect(texel(output,2,6)).toEqual([0,0,255,255]);
 expect(complete(rasterizeMixedSamples({...scene,layers:layers.toReversed()}))).toEqual(output);
});
