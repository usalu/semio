/** 🧩️ Isolated RGBA compositing following https://www.w3.org/TR/compositing-1/. */
import {UnitRetirement,type WorkRetirement} from "@semio-tech/framework-2d-js/retire";
import {validateExtent,validateImage,type PixelImage,type PixelProgress} from "../✍️editing/🟦️.ts";
import {effectWriter,type Effect} from "../🎛️adjust/🟦️.ts";
import {EffectFilterJob,effectSpread,type CompositeEffect} from "./✨️effect/🟦️.ts";
export {EffectFilterJob,effectSpread,MAX_EFFECT_DEVIATION,type CompositeEffect,type CompositeShadow} from "./✨️effect/🟦️.ts";

export type {Effect};
export type CompositeAffine = readonly [number,number,number,number,number,number];
export type CompositeBlend = "normal"|"multiply"|"screen"|"overlay"|"darken"|"lighten"|"colorDodge"|"colorBurn"|"hardLight"|"softLight"|"difference"|"exclusion"|"hue"|"saturation"|"color"|"luminosity"|"maskAlpha"|"maskLuminance";
export type CompositeMask = {width:number;height:number;coverage:Uint8Array;transform:CompositeAffine;invert:boolean};
type LayerProperties = {opacity:number;blend:CompositeBlend;visible:boolean;clipping?:boolean;transform:CompositeAffine;mask:CompositeMask|null};
export type CompositeLayer = LayerProperties & ({kind:"pixels";image:string}|{kind:"group";children:CompositeLayer[];effect?:CompositeEffect}|{kind:"adjustment";brightness:number;contrast:number}|{kind:"effect";effect:Effect});
export type CompositeInput = {width:number;height:number;origin:readonly[number,number];images:Record<string,PixelImage>;layers:CompositeLayer[]};
export type CompositeOptions = {signal?:AbortSignal;chunkPixels?:number;onProgress?:(progress:PixelProgress)=>void};
type Rgb = [number,number,number];
type Mask = Omit<CompositeMask,"transform"> & {inverse:CompositeAffine};
type Style = {opacity:number;blend:CompositeBlend;mask:Mask|null;atop:boolean};
/** ✨️ A filtered scope: its children composited over the enlarged region, then filtered, then drawn as one image. */
type EffectTask={command:Extract<Command,{kind:"draw"}>;scope:CompositeJob;effect:CompositeEffect;filter:EffectFilterJob|null;work:number};
type Box=[number,number,number,number];
const MAX_EFFECT_PIXELS=67108864;
function layerBox(layers:readonly CompositeLayer[],parent:CompositeAffine,images:Record<string,PixelImage>,box:Box):Box{
  for(const layer of layers){
    if(!layer.visible||layer.opacity<=0||masks(layer.blend))continue;
    const world=multiply(parent,layer.transform);
    if(layer.kind==="group"){
      const inner=layerBox(layer.children,world,images,[Infinity,Infinity,-Infinity,-Infinity]),spread=layer.effect?effectSpread(layer.effect):0;
      box=[Math.min(box[0],inner[0]-spread),Math.min(box[1],inner[1]-spread),Math.max(box[2],inner[2]+spread),Math.max(box[3],inner[3]+spread)];
    }else if(layer.kind==="pixels"){
      const image=Object.hasOwn(images,layer.image)?images[layer.image]!:null;if(!image)continue;
      for(const [x,y] of [[0,0],[image.width,0],[0,image.height],[image.width,image.height]] as const){
        const px=world[0]*x+world[2]*y+world[4],py=world[1]*x+world[3]*y+world[5];
        box=[Math.min(box[0],px),Math.min(box[1],py),Math.max(box[2],px),Math.max(box[3],py)];
      }
    }
  }
  return box;
}
type Command = {kind:"begin";depth:number}|{kind:"commit";depth:0}|({depth:number;style:Style}&({kind:"draw";image:PixelImage;inverse:CompositeAffine}|{kind:"end"}|{kind:"adjust";slope:number;intercept:number}|{kind:"effect";apply:ReturnType<typeof effectWriter>}));

const identity:CompositeAffine=[1,0,0,1,0,0];
const blends:readonly string[]=["normal","multiply","screen","overlay","darken","lighten","colorDodge","colorBurn","hardLight","softLight","difference","exclusion","hue","saturation","color","luminosity","maskAlpha","maskLuminance"];
const clamp=(value:number)=>Math.max(0,Math.min(1,value));
const valid=(value:number,min:number,max:number)=>Number.isFinite(value)&&value>=min&&value<=max;
function invalid(message:string):never {throw new RangeError(message);}
const cancelled=():never=>{throw new DOMException("Compositing cancelled","AbortError");};

export function multiply(a:CompositeAffine,b:CompositeAffine):CompositeAffine {
  return [a[0]*b[0]+a[2]*b[1],a[1]*b[0]+a[3]*b[1],a[0]*b[2]+a[2]*b[3],a[1]*b[2]+a[3]*b[3],a[0]*b[4]+a[2]*b[5]+a[4],a[1]*b[4]+a[3]*b[5]+a[5]];
}
export function inverse(m:CompositeAffine):CompositeAffine {
  if(m.length!==6||!m.every(Number.isFinite))invalid("Transform must contain six finite numbers");
  const det=m[0]*m[3]-m[1]*m[2];
  if(!Number.isFinite(det)||Math.abs(det)<1e-12)invalid("Transform must be invertible");
  const result:CompositeAffine=[m[3]/det,-m[1]/det,-m[2]/det,m[0]/det,(m[2]*m[5]-m[3]*m[4])/det,(m[1]*m[4]-m[0]*m[5])/det];
  if(!result.every(Number.isFinite))invalid("Inverse transform exceeds numeric limits");
  return result;
}
/** 📐️ The one rule that places a picture on the pixel grid: document pixel `n` is `[n, n+1)` and is drawn from what covers
 * its centre, so a picture starting at `(x, y)` first draws the first pixel whose centre lies at or past it, and the pixel
 * after its last one follows the same way from its far corner. Rust twin: `on_pixel_grid`. */
export const onPixelGrid=(x:number,y:number):readonly[number,number]=>[Math.ceil(x-0.5-1e-7)+0,Math.ceil(y-0.5-1e-7)+0];
/** 📍️ The cell of a grid that covers `(x, y)`: the sample of an image and the document pixel under the pointer. Rust twin:
 * `pixel_at`. */
export const pixelAt=(x:number,y:number):readonly[number,number]=>[Math.floor(x+1e-7),Math.floor(y+1e-7)];
function indexAt(m:CompositeAffine,x:number,y:number,width:number,height:number):number {
  const [px,py]=pixelAt(m[0]*x+m[2]*y+m[4],m[1]*x+m[3]*y+m[5]);
  return px>=0&&px<width&&py>=0&&py<height?py*width+px:-1;
}
function coverage(mask:Mask|null,x:number,y:number):number {
  if(!mask)return 1;
  const index=indexAt(mask.inverse,x,y,mask.width,mask.height),value=index<0?0:mask.coverage[index]!/255;
  return mask.invert?1-value:value;
}
const luminosity=(c:Rgb)=>0.3*c[0]+0.59*c[1]+0.11*c[2];
const saturation=(c:Rgb)=>Math.max(...c)-Math.min(...c);
function setLuminosity(c:Rgb,value:number):Rgb {
  const delta=value-luminosity(c),out:Rgb=[c[0]+delta,c[1]+delta,c[2]+delta];
  const low=Math.min(...out),high=Math.max(...out);
  if(low<0)for(let i=0;i<3;i++)out[i]=value+(out[i]!-value)*value/(value-low);
  if(high>1)for(let i=0;i<3;i++)out[i]=value+(out[i]!-value)*(1-value)/(high-value);
  return out;
}
function setSaturation(c:Rgb,value:number):Rgb {
  const order=[0,1,2].sort((a,b)=>c[a]!-c[b]!),lo=order[0]!,mid=order[1]!,hi=order[2]!,out:Rgb=[0,0,0];
  if(c[hi]!>c[lo]!){out[mid]=(c[mid]!-c[lo]!)*value/(c[hi]!-c[lo]!);out[hi]=value;}
  return out;
}
function channel(back:number,front:number,mode:CompositeBlend):number {
  switch(mode){
    case "multiply":return back*front;
    case "screen":return back+front-back*front;
    case "overlay":return back<=0.5?2*back*front:1-2*(1-back)*(1-front);
    case "darken":return Math.min(back,front);
    case "lighten":return Math.max(back,front);
    case "colorDodge":return back===0?0:front===1?1:Math.min(1,back/(1-front));
    case "colorBurn":return back===1?1:front===0?0:1-Math.min(1,(1-back)/front);
    case "hardLight":return front<=0.5?2*back*front:1-2*(1-back)*(1-front);
    case "softLight":return front<=0.5?back-(1-2*front)*back*(1-back):back+(2*front-1)*((back<=0.25?((16*back-12)*back+4)*back:Math.sqrt(back))-back);
    case "difference":return Math.abs(back-front);
    case "exclusion":return back+front-2*back*front;
    default:return front;
  }
}
function blend(back:Rgb,front:Rgb,mode:CompositeBlend):Rgb {
  switch(mode){
    case "hue":return setLuminosity(setSaturation(front,saturation(back)),luminosity(back));
    case "saturation":return setLuminosity(setSaturation(back,saturation(front)),luminosity(back));
    case "color":return setLuminosity(front,luminosity(back));
    case "luminosity":return setLuminosity(back,luminosity(front));
    default:return [channel(back[0],front[0],mode),channel(back[1],front[1],mode),channel(back[2],front[2],mode)];
  }
}
const masks=(mode:CompositeBlend):boolean=>mode==="maskAlpha"||mode==="maskLuminance";
function sourceOver(target:Float64Array,index:number,front:Rgb,alpha:number,mode:CompositeBlend,atop:boolean):void {
  if(masks(mode)){target[index+3]!*=mode==="maskAlpha"?alpha:alpha*(0.2126*front[0]+0.7152*front[1]+0.0722*front[2]);return;}
  if(alpha===0||atop&&target[index+3]===0)return;
  if(atop){const under:Rgb=[target[index]!,target[index+1]!,target[index+2]!],over=blend(under,front,mode);for(let c=0;c<3;c++)target[index+c]=under[c]!+(over[c]!-under[c]!)*alpha;return;}
  const back:Rgb=[target[index]!,target[index+1]!,target[index+2]!],ba=target[index+3]!,outAlpha=alpha+ba*(1-alpha),mixed=blend(back,front,mode);
  for(let c=0;c<3;c++)target[index+c]=(alpha*((1-ba)*front[c]!+ba*mixed[c]!)+(1-alpha)*ba*back[c]!)/outAlpha;
  target[index+3]=outAlpha;
}

/** 🧱️ Bounded tile job; input pixel and coverage buffers must remain immutable until completion. */
export class CompositeJob {
  private commands:Command[]=[];
  private effects:EffectTask[]=[];private effectAt=0;private effectWork=0;private effectCompleted=0;
  private buffers:Float64Array[]=[];
  private readonly width:number;
  private readonly height:number;
  private origin:readonly[number,number]|null;
  private readonly count:number;
  private readonly total:number;
  private pixels:Uint8Array|null;
  private tile=0;
  private command=0;
  private offset=0;
  private completed=0;
  private aborted=false;private transferred=false;private outputExposed=false;

  constructor(input:CompositeInput){
    this.count=validateExtent(input.width,input.height);this.width=input.width;this.height=input.height;
    if(input.origin.length!==2||!input.origin.every(Number.isFinite))invalid("Origin must contain two finite coordinates");
    this.origin=[...input.origin];
    if(Object.keys(input.images).length>1024)invalid("Image count exceeds compositor budget");
    for(const image of Object.values(input.images))validateImage(image);
    let nodes=0,maxDepth=0;
    const compile=(layers:CompositeLayer[],parent:CompositeAffine,depth:number,level:number,enabled:boolean)=>{
      if(depth>32||level>63)invalid("Layer nesting exceeds compositor budget");
      maxDepth=Math.max(maxDepth,level);
      let run:{end:number;shown:boolean;opacity:number;blend:CompositeBlend}|null=null;
      for(const [at,layer] of layers.entries()){
        let end=at+1;
        if(!run&&!layer.clipping&&!masks(layer.blend)&&(!layer.visible||layer.kind==="pixels"||layer.kind==="group"))while(layers[end]?.clipping)end++;
        const base=end>at+1;
        if(base){
          if(!valid(layer.opacity,0,1))invalid("Invalid layer style");
          run={end,shown:enabled&&layer.visible&&layer.opacity>0,opacity:layer.opacity,blend:layer.blend};
          if(level>=63)invalid("Layer nesting exceeds compositor budget");
          maxDepth=Math.max(maxDepth,level+1);
          if(run.shown)this.commands.push({kind:"begin",depth:level+1});
        }
        const clipped=run!==null&&!base,height=run?level+1:level,outer=run?run.shown:enabled;
        if(++nodes>1024)invalid("Layer count exceeds compositor budget");
        if(!valid(layer.opacity,0,1)||!blends.includes(layer.blend)||typeof layer.visible!=="boolean")invalid("Invalid layer style");
        inverse(layer.transform);
        const world=multiply(parent,layer.transform),inv=inverse(world),active=outer&&layer.visible&&layer.opacity>0;
        let mask:Mask|null=null;
        if(layer.mask){
          const m=layer.mask;
          if(!(m.coverage instanceof Uint8Array)||m.coverage.length!==validateExtent(m.width,m.height)||typeof m.invert!=="boolean")invalid("Invalid mask coverage");
          inverse(m.transform);
          mask={width:m.width,height:m.height,coverage:m.coverage,invert:m.invert,inverse:inverse(multiply(world,m.transform))};
        }
        const style:Style={opacity:base?1:layer.opacity,blend:base?"normal":layer.blend,mask,atop:clipped};
        if(layer.kind==="group"&&layer.effect){if(active)this.scope(input,layer.children,layer.effect,world,height,style);}
        else if(layer.kind==="pixels"){
          if(masks(layer.blend))invalid("Mask blend requires a group layer");
          const image=Object.hasOwn(input.images,layer.image)?input.images[layer.image]:undefined;
          if(!image)invalid("Layer image is missing");
          if(active)this.commands.push({kind:"draw",depth:height,style,image:{...image},inverse:inv});
        }else if(layer.kind==="group"){
          if(active)this.commands.push({kind:"begin",depth:height+1});
          compile(layer.children,world,depth+1,height+1,active);
          if(active)this.commands.push({kind:"end",depth:height+1,style});
        }else if(layer.kind==="adjustment"){
          if(!valid(layer.brightness,-1,1)||!valid(layer.contrast,-1,1))invalid("Adjustment exceeds allowed range");
          const slope=2**(layer.contrast*4);
          if(active)this.commands.push({kind:"adjust",depth:height,style,slope,intercept:(layer.brightness-0.5)*slope+0.5});
        }else if(layer.kind==="effect"){
          const apply=effectWriter(layer.effect);
          if(active)this.commands.push({kind:"effect",depth:height,style,apply});
        }else invalid("Unknown layer kind");
        if(run&&at+1===run.end){if(run.shown)this.commands.push({kind:"end",depth:level+1,style:{opacity:run.opacity,blend:run.blend,mask:null,atop:false}});run=null;}
      }
    };
    compile(input.layers,identity,0,0,true);
    this.commands.push({kind:"commit",depth:0});
    this.total=this.commands.length*this.count+this.effectWork;
    for(let i=0;i<=maxDepth;i++)this.buffers.push(new Float64Array(256*4));
    this.pixels=new Uint8Array(this.count*4);
  }

  /** ✨️ Plans one filtered scope over its content, clipped to the canvas enlarged by the effect's spread. */
  private scope(input:CompositeInput,children:CompositeLayer[],effect:CompositeEffect,world:CompositeAffine,depth:number,style:Style):void{
    const spread=effectSpread(effect),box=layerBox(children,world,input.images,[Infinity,Infinity,-Infinity,-Infinity]),[ox,oy]=this.origin!;
    const left=Math.floor(Math.max(box[0]-ox,-spread))-spread,top=Math.floor(Math.max(box[1]-oy,-spread))-spread,right=Math.ceil(Math.min(box[2]-ox,this.width+spread))+spread,bottom=Math.ceil(Math.min(box[3]-oy,this.height+spread))+spread;
    const width=right-left,height=bottom-top;
    if(!(width>2*spread&&height>2*spread))return;
    if(width*height>MAX_EFFECT_PIXELS)invalid("Effect region exceeds compositor budget");
    const scope=new CompositeJob({width,height,origin:[ox+left,oy+top],images:input.images,layers:[{kind:"group",children,opacity:1,blend:"normal",visible:true,transform:world,mask:null}]});
    const command:Extract<Command,{kind:"draw"}>={kind:"draw",depth,style,image:{width,height,pixels:new Uint8Array(0)},inverse:[1,0,0,1,-(ox+left),-(oy+top)]};
    const work=scope.total+new EffectFilterJob({width,height,pixels:new Uint8Array(0)},effect).total;
    this.commands.push(command);this.effects.push({command,scope,effect,filter:null,work});this.effectWork+=work;
  }

  advance(budget=65536):PixelProgress {
    if(this.aborted)cancelled();
    if(!Number.isInteger(budget)||budget<1||budget>1048576)invalid("Compositing grant must be between 1 and 1048576");
    while(budget>0&&this.effectAt<this.effects.length){
      const task=this.effects[this.effectAt]!;
      if(!task.filter){
        const before=task.scope.progress().completed,progress=task.scope.advance(Math.min(budget,1048576));
        this.effectCompleted+=progress.completed-before;budget-=progress.completed-before;
        if(progress.done)task.filter=new EffectFilterJob(task.scope.result(),task.effect);
      }else{
        const spent=task.filter.advance(budget);this.effectCompleted+=spent;budget-=spent;
        if(task.filter.done()){task.command.image=task.filter.result();task.filter=null;task.scope.cancel();this.effectAt++;}
      }
    }
    if(this.effectAt<this.effects.length)return this.progress();
    while(budget-->0&&this.tile<this.count){
      const command=this.commands[this.command]!,p=this.tile+this.offset,index=this.offset*4;
      const x=this.origin![0]+p%this.width+0.5,y=this.origin![1]+Math.floor(p/this.width)+0.5,target=this.buffers[command.depth]!;
      if(command.kind==="begin")target.fill(0,index,index+4);
      else if(command.kind==="commit"){
        for(let c=0;c<4;c++)this.pixels![p*4+c]=Math.round(clamp(target[index+c]!)*255);
        target.fill(0,index,index+4);
      }else {
        const amount=command.style.opacity*coverage(command.style.mask,x,y);
        if(command.kind==="draw"){
          const at=indexAt(command.inverse,x,y,command.image.width,command.image.height)*4;
          if(at>=0){const data=command.image.pixels;sourceOver(target,index,[data[at]!/255,data[at+1]!/255,data[at+2]!/255],data[at+3]!/255*amount,command.style.blend,command.style.atop);}
        }else if(command.kind==="end")sourceOver(this.buffers[command.depth-1]!,index,[target[index]!,target[index+1]!,target[index+2]!],target[index+3]!*amount,command.style.blend,command.style.atop);
        else if(target[index+3]!>0){
          const back:Rgb=[target[index]!,target[index+1]!,target[index+2]!];
          let front:Rgb;
          if(command.kind==="adjust")front=back.map(c=>clamp(c*command.slope+command.intercept)) as Rgb;
          else{const pixel=Uint8Array.from({length:4},(_,c)=>Math.round(clamp(target[index+c]!)*255));command.apply(pixel,0,p%this.width,Math.floor(p/this.width),255);front=[pixel[0]!/255,pixel[1]!/255,pixel[2]!/255];}
          const mixed=blend(back,front,command.style.blend);
          for(let c=0;c<3;c++)target[index+c]=back[c]!*(1-amount)+mixed[c]!*amount;
        }
      }
      this.completed++;
      if(++this.offset===Math.min(256,this.count-this.tile)){
        this.offset=0;
        if(++this.command===this.commands.length){this.command=0;this.tile+=Math.min(256,this.count-this.tile);}
      }
    }
    return this.progress();
  }

  progress():PixelProgress {const completed=this.completed+this.effectCompleted;return {completed,total:this.total,done:completed===this.total};}
  cancel():void {this.aborted=true;if(this.outputExposed)this.pixels=null;}
  result():PixelImage {
    if(this.aborted)cancelled();
    if(this.progress().completed!==this.total)throw new Error("Compositing is incomplete");
    this.outputExposed=true;return {width:this.width,height:this.height,pixels:this.pixels!};
  }
  intoRetirement():{job:WorkRetirement;output:PixelImage|null}{
    if(this.transferred)throw Error("Compositor owner already transferred");this.transferred=true;
    const output=!this.aborted&&this.progress().completed===this.total?{width:this.width,height:this.height,pixels:this.pixels!}:null;
    if(output)this.pixels=null;this.aborted=true;let slot=0;
    const job=new UnitRetirement(()=>{
      if(slot===0){if(this.effects.length){this.effects.pop();return false;}if(this.commands.length){this.commands.pop();return false;}this.commands=[];}
      else if(slot===1){if(this.buffers.length){this.buffers.pop();return false;}this.buffers=[];}
      else if(slot===2)this.pixels=null;
      else this.origin=null;
      slot++;return slot===4;
    });return{job,output};
  }
}

/** ⏳️ Publishes only a completed candidate and yields between bounded compositing grants. */
export async function compositeImage(input:CompositeInput,options:CompositeOptions={}):Promise<PixelImage> {
  if(options.signal?.aborted)cancelled();
  const job=new CompositeJob(input);
  try {
    for(;;){
      if(options.signal?.aborted)cancelled();
      const progress=job.advance(options.chunkPixels);options.onProgress?.(progress);
      if(options.signal?.aborted)cancelled();
      if(progress.done)return job.result();
      await new Promise<void>(resolve=>setTimeout(resolve,0));
    }
  }catch(error){job.cancel();throw error;}finally{const retired=job.intoRetirement().job,grant=Number.isSafeInteger(options.chunkPixels)&&options.chunkPixels!>0?options.chunkPixels!:65536;while(!retired.terminalIsEmpty()){retired.advance(grant);if(!retired.terminalIsEmpty())await new Promise<void>(resolve=>setTimeout(resolve,0));}}
}
