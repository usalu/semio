/** 🏔️ Large pictures: many full-width layers per band, one band of an A0 sheet at 300 dpi, and the scale suggested
 * when effects do not fit. Copied to `📷️raster/🧪️tests/🏔️limits/🟦️.ts` once the edits are applied. */
import {test,expect} from "bun:test";
import {stock} from "../../../🎨️paint/🧪️tests/🎟️funding/🟦️.ts";
import {RasterSceneJob,type RasterSceneInput} from "../../🟦️.ts";
import {effectsFit,largestEffectScale} from "../../../../🧮️geometry/🧾️export-runs/🟦️.ts";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🏔️limits/🔣️.json";

type Group={id:string;opacity:number;from:number;to:number;inside?:string};
const colors=fixture.stack.colors as [number,number,number,number][],groups=fixture.stack.groups as Group[];
const scopes=(layer:number)=>groups.filter(group=>layer>=group.from&&layer<group.to);
function scene(width:number,height:number,layers:number,maxPixels:number,grouped:boolean):RasterSceneInput{
 const to=(x:number,y:number)=>[x,y],segments=[{kind:"move",to:to(-1,-1)},{kind:"line",to:to(width+1,-1)},{kind:"line",to:to(width+1,height+1)},{kind:"line",to:to(-1,height+1)},{kind:"close"}];
 const nodes=Array.from({length:layers},(_,layer)=>({id:"layer-"+layer,groups:grouped?scopes(layer).map(group=>({id:group.id,opacity:group.opacity,blendMode:"normal"})):[],transform:[1,0,0,1,0,0],opacity:1,blendMode:"normal",visible:true,content:{kind:"path",segments,fillRule:"nonzero",fill:{kind:"solid",color:colors[layer%colors.length]},stroke:null}}));
 return{width,height,origin:[0,0],tolerance:fixture.stack.tolerance,maxPixels,maxSourceBytes:1000,assets:[],nodes} as unknown as RasterSceneInput;
}
function painted(input:RasterSceneInput):Uint8Array{const job=new RasterSceneJob(input);while(!job.advance(4096,stock(4096)).done){}return job.result().pixels;}
type Pixel=[number,number,number,number];
function over(back:Pixel,front:Pixel,opacity:number):Pixel{
 const alpha=front[3]*opacity;if(alpha===0)return back;const out=alpha+back[3]*(1-alpha);
 return[...[0,1,2].map(c=>(alpha*front[c]!+(1-alpha)*back[3]*back[c]!)/out),out] as Pixel;
}
/** 🧮️ The same stack composited by hand, on the eight-bit colour each layer is painted with. */
function expected(layers:number,grouped:boolean):number[]{
 const stack:{group:Group|null;pixel:Pixel}[]=[{group:null,pixel:[0,0,0,0]}];
 const close=()=>{const top=stack.pop()!,below=stack.at(-1)!;below.pixel=over(below.pixel,top.pixel,top.group!.opacity);};
 for(let layer=0;layer<layers;layer++){
  const wanted=grouped?scopes(layer):[];
  while(stack.length>1&&!wanted.includes(stack.at(-1)!.group!))close();
  for(const group of wanted.slice(stack.length-1))stack.push({group,pixel:[0,0,0,0]});
  const top=stack.at(-1)!,color=colors[layer%colors.length]!.map(value=>Math.round(value*255)/255) as Pixel;top.pixel=over(top.pixel,color,1);
 }
 while(stack.length>1)close();
 return stack[0]!.pixel.map(value=>Math.round(value*255));
}
const near=(actual:Uint8Array,at:number,wanted:number[])=>{for(let c=0;c<4;c++)expect(Math.abs(actual[at*4+c]!-wanted[c]!)).toBeLessThanOrEqual(1);};

function stacked({height,rows,maxPixels}:{height:number;rows:number;maxPixels:number}):void{
 const{width,layers,probes}=fixture.stack,banded=new Uint8Array(width*height*4);
 for(let top=0;top<height;top+=rows)banded.set(painted({...scene(width,height,layers,maxPixels,true),rows:[top,rows]}),top*width*4);
 const whole=painted(scene(width,height,layers,67108864,true));
 expect(banded.findIndex((value,at)=>value!==whole[at])).toBe(-1);
 for(const x of probes)near(banded,x,expected(layers,true));
}
test("a band holds one tile, whatever the number of full-width layers",()=>stacked(fixture.stack),60000);
test.skipIf(!process.env.SEMIO_BENCH)("benchmark: a hundred full-width layers over export-sized bands",()=>stacked(fixture.benchmark),600000);
test("one band of an A0 sheet at 300 dpi",()=>{
 const{width,height,top,rows,layers,maxPixels,probes}=fixture.a0,pixels=painted({...scene(width,height,layers,maxPixels,false),rows:[top,rows]});
 expect(pixels.length).toBe(width*rows*4);
 for(const x of probes)near(pixels,(rows-1)*width+x,expected(layers,false));
},600000);

type Scope={blur:number;shadow?:{dx:number;dy:number;blur:number}};
const spread=(list:Scope[],scale:number)=>list.reduce((sum,{blur,shadow})=>sum+Math.ceil(3*blur*scale)+(shadow?Math.ceil(Math.max(Math.abs(shadow.dx),Math.abs(shadow.dy))*scale+3*shadow.blur*scale)+1:0),0);
test("the suggested scale fits, with nested effects too",()=>{
 for(const{width,height,scale,scopes:list}of fixture.suggestions as {width:number;height:number;scale:number;scopes:Scope[]}[]){
  expect(effectsFit(width,height,spread(list,scale))).toBe(false);
  const smaller=largestEffectScale(width,height,scale,spread(list,scale),list.length)!;
  expect(smaller).toBeGreaterThan(0);expect(smaller).toBeLessThan(scale);
  const side=(length:number)=>Math.max(1,Math.ceil(length*smaller/scale));
  expect(effectsFit(side(width),side(height),spread(list,smaller))).toBe(true);
 }
});
