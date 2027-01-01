/** 🧪 Cross-checks the software viewport face pass against prior pixel and paint-order oracles. */
import {expect,test} from "bun:test";
import {texelFloor} from "./ifc-cpu-texel-floor.ts";
import fraction from "./ifc-cpu-texture-oracle.expected.json";
import fixture from "./ifc-mixed-sample-raster-case.json";
import {rasterizeMixedSamples,type MixedSampleScene} from "./ifc-mixed-sample-raster.ts";
import {prepareGpuFacePass,type GpuFace,type GpuFacePass,type ScreenTriangle} from "./ifc-mixed-gpu-face-plan.ts";
import {paintRepeatPreview} from "./ifc-repeat-cpu-preview.ts";
import {rasterizeCpuFacePass} from "./ifc-cpu-face-pass.ts";

type Image={width:number;height:number;rgba:Uint8Array};
const read=(image:Image)=>image.rgba;
function finish<T>(job:Generator<unknown,T,unknown>):T{
 let step=job.next();
 while(!step.done)step=job.next();
 return step.value;
}
const texel=(data:Uint8ClampedArray,width:number,x:number,y:number)=>[...data.slice(4*(y*width+x),4*(y*width+x)+4)];

test("the complete face pass agrees with the mixed texture oracle for both signed wrap axes",()=>{
 const scene=fixture as unknown as MixedSampleScene;
 const image={...scene.image,rgba:Uint8Array.from(scene.image.rgba)};
 for(const axis of ["s","t"] as const){
  const layers=scene.layers.map(layer=>({...layer,axis}));
  const commands=layers.map(layer=>({
   kind:"texture" as const,image,opacity:1,
   address:axis==="s"?"repeat-s" as const:"repeat-t" as const,
   points:layer.vertices.map(([x,y])=>[x,y]) as unknown as ScreenTriangle,
   uv:layer.vertices.map(([, ,u,v])=>[u,v]) as unknown as ScreenTriangle,
  }));
  const actual=finish(rasterizeCpuFacePass({commands,picks:[]},scene.width,scene.height,read));
  expect(actual).toEqual(finish(rasterizeMixedSamples({...scene,layers})));
  expect([...(actual??[])]).toEqual(fraction[axis==="s"?"repeat_s":"repeat_t"].rgba);
 }
});

test("adjacent tiles resolve the actual face blend and painter order without a dark shared edge",()=>{
 const [a,b,c,d]=[[0,0,0],[64,0,0],[64,64,0],[0,64,0]] as const;
 const [left,right]=[[a,b,c],[a,c,d]] as const;
 const flat=(fill:string,points:GpuFace["points"]):GpuFace<Image>=>({points,paint:{fill,opacity:1},cornerOffset:0});
 const image={width:2,height:1,rgba:Uint8Array.from([255,0,0,255,255,0,0,255])};
 const texture=(points:GpuFace["points"],corners:ScreenTriangle):GpuFace<Image>=>({
  points,paint:{fill:"#000000",opacity:.5},cornerOffset:0,texture:{image,corners,repeatBoth:true},
 });
 const faces=[flat("#00ff00",left),flat("#00ff00",right),
  texture(left,[[0,0],[4,0],[4,1]]),texture(right,[[0,0],[4,1],[0,1]]),
  flat("#0000ff",[[36,36,1],[64,36,1],[36,64,1]])];
 const plan=finish(prepareGpuFacePass(faces,{pixelRatio:1,miterLimit:10,surfaceEdges:false,selected:""}))!;
 const output=finish(rasterizeCpuFacePass(plan,64,64,read))!;
 for(const p of [15,31,32,55])expect(texel(output,64,p,p)).toEqual([128,128,0,255]);
 expect(texel(output,64,43,43)).toEqual([0,0,255,255]);
});

test("explicit budgets stop before publishing pixels and abort releases a yielded frame",()=>{
 const triangle=[[0,0],[64,0],[0,64]] as const;
 const image={width:2,height:2,rgba:new Uint8Array(16)},plan:GpuFacePass<Image>={
  commands:[{kind:"texture",image,address:"clamp",opacity:1,points:triangle,uv:triangle}],picks:[],
 };
 let reads=0;
 const source=(i:Image)=>{reads++;return read(i);};
 expect(finish(rasterizeCpuFacePass(plan,64,64,source,{maxSamples:10}))).toBeUndefined();
 expect(reads).toBe(0);
 expect(finish(rasterizeCpuFacePass(plan,64,64,source,{maxTextureBytes:4}))).toBeUndefined();
 expect(reads).toBe(0);
 const cancel=new AbortController(),frame=rasterizeCpuFacePass(plan,64,64,source,{signal:cancel.signal});
 expect(frame.next().done).toBe(false);
 cancel.abort();
 expect(()=>frame.next()).toThrow();
});

test("WebGL absence still publishes exactly one complete textured bitmap and ordered picks",()=>{
 const image={width:2,height:1,getContext:()=>({getImageData:()=>({data:Uint8ClampedArray.from([255,0,0,255,255,0,0,255])})})} as unknown as HTMLCanvasElement;
 const frames:Uint8ClampedArray[]=[];
 let drawn=0,webglRequests=0;
 const document={createElement(){
  return {width:0,height:0,getContext(kind:string){
   if(kind==="webgl2"){webglRequests++;return null;}
   return {createImageData:(width:number,height:number)=>({data:new Uint8ClampedArray(width*height*4)}),
    putImageData:(image:{data:Uint8ClampedArray})=>frames.push(image.data)};
  }};
 }};
 const context={canvas:{ownerDocument:document,width:64,height:64},miterLimit:10,globalCompositeOperation:"source-over",
  getTransform:()=>({isIdentity:true}),save(){},restore(){},drawImage(){drawn++;},
 } as unknown as CanvasRenderingContext2D;
 const pick:number[]=[];
 const [a,b,c,d]=[[0,0,0],[64,0,0],[64,64,0],[0,64,0]] as const;
 const [left,right]=[[a,b,c],[a,c,d]] as const;
 const faces:GpuFace<HTMLCanvasElement>[]=[left,right].map(points=>({
  points,paint:{fill:"#0000ff",opacity:1},cornerOffset:0,
  texture:{image,repeatBoth:true,corners:[[0,0],[3,0],[3,1]]},
 }));
 const painted=finish(paintRepeatPreview(context,faces,{pixelRatio:1,selected:"",surfaceEdges:false},{add(index){pick.push(index);}}));
 expect(painted).toBe(true);
 expect([webglRequests,drawn,frames.length]).toEqual([1,1,1]);
 expect(pick).toEqual([0,1]);
 expect(texel(frames[0]!,64,31,31)).toEqual([255,0,0,255]);
});

test("prepared binary UVs preserve both sides of integer texel boundaries",()=>{
 expect((.1+.1+14*1.1285714285714286)/16).toBe(1);
 expect(texelFloor(.1,.1,1.1285714285714286,16)(1,1,14)).toBe(0);
 expect(texelFloor(-.1,-.1,-1.1285714285714286,16)(1,1,14)).toBe(-1);
 expect(texelFloor(-.1,-.1,-1.1285714285714288,16)(1,1,14)).toBe(-2);
 expect(texelFloor(.25,.25,1.75,16)(4,4,8)).toBe(1);
 expect(texelFloor(0,-1,2,16)(1,11,4)).toBe(-1);
 expect(texelFloor(-Number.MIN_VALUE,0,0,16)(1,1,14)).toBe(-1);
});
