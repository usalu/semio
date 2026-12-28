/** 📄️ Resumable PDF page import: interprets a page program into editable draw layers; what Draw cannot represent is counted; twin of `🦀️.rs`. */
import {binary64} from "@semio-tech/framework/value/ieee754";
import {DrawingAssetsOwner,drawingPathFromGeometry,type DrawingColor,type DrawingFill,type DrawingImageAsset,type DrawingLayerNode,type DrawingStroke,type PathGeometrySegment} from "../../../../../../../../🧬️schema/🟦️.ts";
import type {DrawingSnapshot} from "../../../../../../../../🧬️schema/📸️snapshot/🟦️.ts";
import {drawingMatrixToTransform,drawingTransformToWords} from "../../../../../../../../🧬️schema/🧮️geometry/↗️affine/🟦️.ts";
import {multiply,type Matrix,type Point} from "../../../../../../../../🧬️schema/🧮️geometry/🟦️.ts";
import {AdmissionJob,assetName,EncodeJob,PICTURE_FAULTS,probePicture} from "../../../../../../../../🧬️schema/🖼️picture-pixels/🟦️.ts";
import {PdfRefusal,type PdfArg,type PdfBox,type PdfOperator,type PdfPageProgram,type PdfRaster,type PdfResources,type PdfSpace} from "./📜️program/🟦️.ts";
import {initial,rgb,shadingStops} from "./🎨️paint/🟦️.ts";
import {admitRaster,RasterConversion} from "./🖼️image/🟦️.ts";
import type {PdfDroppedKind,PdfImportReport} from "./📢️report/🟦️.ts";

/** 📏️ The bounds of one import. */
export interface PdfImportLimits {operators:number;layers:number;segments:number;formDepth:number;imagePixels:number}
export const PDF_IMPORT_LIMITS:PdfImportLimits={operators:1_000_000,layers:4_000,segments:2_000_000,formDepth:12,imagePixels:16_777_216};
/** ⏱️ How far an import is. */
export interface PdfImportProgress {completed:number;pending:number;done:boolean}

const IDENTITY:Matrix=[1,0,0,1,0,0],ROOT="pdf",MAXIMUM_NESTING=30,MAXIMUM_DASHES=64,MAXIMUM_OPERANDS=32,PIXEL_BUDGET=16_384,MARKED_DEPTH=64,STATE_DEPTH=256,NAME_CHARS=64,DEFAULT_MITER=4,MAXIMUM_MITER=1000;
type Rgba=[number,number,number,number];
type Layer=DrawingLayerNode&{id:string;children?:Layer[]};
type Clip={segments:PathGeometrySegment[];evenOdd:boolean};
type Scope={serial:number;name:string;visible:boolean;opacity:number;blend:string;isolation:boolean;clip?:Clip;limit?:PathGeometrySegment[]};
type Open={scope:Scope;id:string;children:Layer[];exceeded:boolean};
type Colour={space:PdfSpace;values:number[];pattern?:string};
type TextState={charSpacing:number;wordSpacing:number;scale:number;leading:number;font:string;size:number;rise:number;mode:number};
type State={ctm:Matrix;fill:Colour;stroke:Colour;fillAlpha:number;strokeAlpha:number;blend:string;width:number;cap:0|1|2;join:0|1|2;miter:number;dash:number[];phase:number;clips:Scope[];text:TextState};
type Ink={color:Rgba;matrix?:undefined}|{radial:boolean;coords:number[];stops:[number,Rgba][];matrix:Matrix;color?:undefined};
type Line={ink:Ink;width:number;cap:0|1|2;join:0|1|2;miter:number;dash:number[];phase:number};
type Style={chain:Scope[];fill?:{ink:Ink;evenOdd:boolean};line?:Line;ctm:Matrix;blend:string};
type Frame={form?:string;at:number;states:number;marked:number;scope?:Scope;base:Matrix};
type Placed={chain:Scope[];name:string;matrix:Matrix;opacity:number;blend:string;visible:boolean;size:[number,number]};

const apply=(m:Matrix,p:Point):Point=>[m[0]*p[0]+m[2]*p[1]+m[4],m[1]*p[0]+m[3]*p[1]+m[5]];
function invert(m:Matrix):Matrix|undefined {
  const determinant=m[0]*m[3]-m[1]*m[2];
  if(determinant===0||!Number.isFinite(determinant))return;
  const a=m[3]/determinant,b=-m[1]/determinant,c=-m[2]/determinant,d=m[0]/determinant;
  return [a,b,c,d,-(a*m[4]+c*m[5]),-(b*m[4]+d*m[5])];
}
const scaleOf=(m:Matrix):number=>Math.sqrt(Math.abs(m[0]*m[3]-m[1]*m[2]));
function similar(m:Matrix):boolean {
  const x=m[0]*m[0]+m[1]*m[1],y=m[2]*m[2]+m[3]*m[3],dot=m[0]*m[2]+m[1]*m[3],tolerance=1e-9*Math.max(x,y);
  return x>0&&Math.abs(x-y)<=tolerance&&Math.abs(dot)<=tolerance;
}
const same=(a:Matrix,b:Matrix):boolean=>a.every((value,index)=>value===b[index]);
/** 🌗️ A radial gradient stays a circle only under a similarity; otherwise its layer keeps the gradient's own space. */
const ownSpace=(ink:Ink):Matrix|undefined=>ink.matrix&&ink.radial&&!similar(ink.matrix)&&invert(ink.matrix)?ink.matrix:undefined;
function mapped(segment:PathGeometrySegment,m:Matrix):PathGeometrySegment {
  switch(segment.kind){
    case "move":case "line":return {kind:segment.kind,to:apply(m,segment.to)};
    case "quad":return {kind:"quad",ctrl:apply(m,segment.ctrl),to:apply(m,segment.to)};
    case "cubic":return {kind:"cubic",ctrl1:apply(m,segment.ctrl1),ctrl2:apply(m,segment.ctrl2),to:apply(m,segment.to)};
    default:return segment;
  }
}
const transformed=(segments:readonly PathGeometrySegment[],m:Matrix):PathGeometrySegment[]=>same(m,IDENTITY)?[...segments]:segments.map(segment=>mapped(segment,m));
function points(segment:PathGeometrySegment):Point[] {
  switch(segment.kind){
    case "move":case "line":case "arc":return [segment.to];
    case "quad":return [segment.ctrl,segment.to];
    case "cubic":return [segment.ctrl1,segment.ctrl2,segment.to];
    default:return [];
  }
}
function extent(segments:readonly PathGeometrySegment[]):PdfBox {
  const box:PdfBox=[Infinity,Infinity,-Infinity,-Infinity];
  for(const segment of segments)for(const p of points(segment)){box[0]=Math.min(box[0],p[0]);box[1]=Math.min(box[1],p[1]);box[2]=Math.max(box[2],p[0]);box[3]=Math.max(box[3],p[1]);}
  return box;
}
const rectangle=(x:number,y:number,w:number,h:number):PathGeometrySegment[]=>[{kind:"move",to:[x,y]},{kind:"line",to:[x+w,y]},{kind:"line",to:[x+w,y+h]},{kind:"line",to:[x,y+h]},{kind:"close"}];
const drawable=(segments:readonly PathGeometrySegment[]):boolean=>segments.some(segment=>segment.kind!=="move"&&segment.kind!=="close");
const numbers=(args:readonly PdfArg[],count:number):number[]|undefined=>args.length===count&&args.every(value=>typeof value==="number"&&Number.isFinite(value))?args as number[]:undefined;
const nameAt=(args:readonly PdfArg[],at:number):string|undefined=>typeof args[at]==="string"?args[at] as string:undefined;
const BLENDS:Record<string,string>={Normal:"normal",Compatible:"normal",Multiply:"multiply",Screen:"screen",Overlay:"overlay",Darken:"darken",Lighten:"lighten",ColorDodge:"colorDodge",ColorBurn:"colorBurn",HardLight:"hardLight",SoftLight:"softLight",Difference:"difference",Exclusion:"exclusion",Hue:"hue",Saturation:"saturation",Color:"color",Luminosity:"luminosity"};
const clippedName=(name:string,fallback:string):string=>[...name.trim()].slice(0,NAME_CHARS).join("")||fallback;
const sameLine=(a:Line|undefined,b:Line|undefined):boolean=>JSON.stringify(a)===JSON.stringify(b);
const matches=(a:Style,b:Style):boolean=>JSON.stringify(a.fill)===JSON.stringify(b.fill)&&sameLine(a.line,b.line)&&a.ctm.slice(0,4).every((value,index)=>value===b.ctm[index])&&a.blend===b.blend&&a.chain.length===b.chain.length&&a.chain.every((scope,index)=>scope.serial===b.chain[index]!.serial);
const words=(rgba:Rgba):DrawingColor=>[binary64(rgba[0]),binary64(rgba[1]),binary64(rgba[2]),binary64(rgba[3])];
const baseOf=(id:string,name:string,matrix:Matrix)=>({id,name,visible:true,locked:false,opacity:binary64(1),blendMode:"normal",transform:drawingTransformToWords(drawingMatrixToTransform(matrix)),attributes:{fillRule:"nonzero" as const}});

/** 📷️ The admission of the embedded JPEG itself, where the image draws it unchanged: no mask, colour key, inverted decode, turn or other extent. */
const originalJpeg=(raster:PdfRaster):AdmissionJob|undefined=>{
  if(raster.encoding!=="jpeg"||raster.imageMask||raster.softMask||raster.mask||raster.colorKey?.length||raster.decode?.[0]===1)return undefined;
  try{
    const data=Uint8Array.from(raster.data),info=probePicture(data);
    return info.orientation===1&&info.width===raster.width&&info.height===raster.height?new AdmissionJob(data):undefined;
  }catch{return undefined;}
};
/** 📢️ What a picture that cannot be stored is counted as. */
const leftOut=(error:Error):PdfDroppedKind=>error.message==="colour-function"?"colour-function":[PICTURE_FAULTS.tooManyPixels,PICTURE_FAULTS.fileTooLarge].some(limit=>limit===error.message)?"image-limit":"image-invalid";

/** 🧭️ The crop box within the media box, and the matrix from PDF user space to the y-down page. */
export function pdfPageFrame(program:PdfPageProgram):{matrix:Matrix;size:[number,number]} {
  const normal=(b:PdfBox):PdfBox=>[Math.min(b[0],b[2]),Math.min(b[1],b[3]),Math.max(b[0],b[2]),Math.max(b[1],b[3])];
  const media=normal(program.mediaBox??[0,0,612,792]),crop=program.cropBox?normal(program.cropBox):media,rotate=program.rotate??0;
  const x0=Math.max(crop[0],media[0]),y0=Math.max(crop[1],media[1]),x1=Math.min(crop[2],media[2]),y1=Math.min(crop[3],media[3]);
  const u=program.userUnit!==undefined&&Number.isFinite(program.userUnit)&&program.userUnit>0?program.userUnit:1;
  const width=(x1-x0)*u,height=(y1-y0)*u;
  if(!(width>0&&height>0&&Number.isFinite(width)&&Number.isFinite(height))||rotate%90!==0)throw new PdfRefusal("page-box");
  switch((rotate%360+360)%360){
    case 90:return {matrix:[0,u,u,0,-y0*u,-x0*u],size:[height,width]};
    case 180:return {matrix:[-u,0,0,u,x1*u,-y0*u],size:[width,height]};
    case 270:return {matrix:[0,-u,-u,0,y1*u,x1*u],size:[height,width]};
    default:return {matrix:[u,0,0,-u,-x0*u,y1*u],size:[width,height]};
  }
}

/** 🏗️ One page import with retained progress; refusals leave no partial drawing behind. */
export class PdfImportJob {
  private readonly resources:PdfResources;private readonly report:PdfImportReport;private readonly page:[number,number];
  private states:State[]=[];private state:State;private frames:Frame[];private marked:(Scope|undefined)[]=[];
  private path:PathGeometrySegment[]=[];private current:Point|undefined;private start:Point=[0,0];private clip:boolean|undefined;
  private textMatrix:Matrix=IDENTITY;private lineMatrix:Matrix=IDENTITY;private glyphs:{style:Style;segments:PathGeometrySegment[];content:string}|undefined;
  private open:Open[]=[];private serial=0;private layers=0;private segments=0;private completed=0;private pixels=0;
  private image:{conversion?:RasterConversion;key:string;layer:Placed;encoder?:EncodeJob;admission?:AdmissionJob}|undefined;private assets:[string,DrawingImageAsset][]=[];private cache=new Map<string,string>();
  private document:DrawingSnapshot|undefined;private failed:PdfRefusal|undefined;
  constructor(private readonly program:PdfPageProgram,id:string,private readonly limits:PdfImportLimits=PDF_IMPORT_LIMITS,private readonly root:string=ROOT){
    if(program.encrypted)throw new PdfRefusal("encrypted");
    if(!id||!root)throw new PdfRefusal("unavailable");
    if(program.operators.length>limits.operators)throw new PdfRefusal("too-many-operators");
    const frame=pdfPageFrame(program),black=():Colour=>({space:{family:"gray"},values:[0]});
    this.page=frame.size;this.resources=program.resources??{};
    this.state={ctm:frame.matrix,fill:black(),stroke:black(),fillAlpha:1,strokeAlpha:1,blend:"normal",width:1,cap:0,join:0,miter:10,dash:[],phase:0,clips:[],text:{charSpacing:0,wordSpacing:0,scale:1,leading:0,font:"",size:0,rise:0,mode:0}};
    this.frames=[{at:0,states:0,marked:0,base:frame.matrix}];
    this.report={pages:program.pages??1,page:program.page??1,dropped:{}};
    if(program.annotations)this.report.dropped.annotation=program.annotations;
    if(program.group?.isolated)this.report.dropped["isolated-page-group"]=1;
    if(program.group?.knockout)this.report.dropped.knockout=1;
    this.document={schema:"drawing.document",id,title:clippedName(program.title??"","PDF"),layers:[],assets:DrawingAssetsOwner.fromEntriesCold([]),artboard:{width:binary64(frame.size[0]),height:binary64(frame.size[1])}};
  }
  dropped():PdfImportReport {return this.report;}
  /** ⚖️ What the import has cost so far, in the units of its limits. */
  usage():PdfImportLimits {return {operators:this.completed,layers:this.layers,segments:this.segments,formDepth:0,imagePixels:this.pixels};}
  cancel():void {this.release(new PdfRefusal("cancelled"));}
  private release(refusal:PdfRefusal):void {this.failed=refusal;this.frames=[];this.states=[];this.open=[];this.glyphs=undefined;this.image=undefined;this.document=undefined;this.path=[];this.assets=[];this.cache.clear();}
  private operators(form:string|undefined):readonly PdfOperator[] {return form===undefined?this.program.operators:this.resources.forms?.[form]?.operators??[];}
  private remaining():number {return this.frames.reduce((sum,frame)=>sum+Math.max(0,this.operators(frame.form).length-frame.at),0)+(this.image?1:0);}
  /** ⏭️ Runs at most `maximum` operators or image turns. */
  advance(maximum:number):PdfImportProgress {
    if(this.failed)throw this.failed;
    if(!Number.isSafeInteger(maximum)||maximum<1||!this.document)throw new PdfRefusal("unavailable");
    for(let turn=0;turn<maximum&&this.frames.length;turn++){
      try{this.turn();}catch(error){if(error instanceof PdfRefusal)this.release(error);throw error;}
      if(this.image&&(this.image.encoder||this.image.admission))break;
    }
    return {completed:this.completed,pending:this.remaining(),done:this.frames.length===0};
  }
  /** 📤️ The finished drawing and what was left out. */
  take():{document:DrawingSnapshot;report:PdfImportReport} {
    if(this.failed)throw this.failed;
    const document=this.document;
    if(this.frames.length||!document)throw new PdfRefusal("unavailable");
    document.assets=DrawingAssetsOwner.fromEntriesCold(this.assets);
    this.document=undefined;
    return {document,report:this.report};
  }
  private count(kind:PdfDroppedKind):void {this.report.dropped[kind]=(this.report.dropped[kind]??0)+1;}
  private turn():void {
    if(this.image){this.convert();return;}
    const frame=this.frames.at(-1)!,operator=this.operators(frame.form)[frame.at++];
    if(!operator){this.leave();return;}
    if(++this.completed>this.limits.operators)throw new PdfRefusal("too-many-operators");
    this.execute(operator);
  }
  private leave():void {
    this.flush();
    const frame=this.frames.pop()!;
    this.path=[];this.current=undefined;this.clip=undefined;
    if(!this.frames.length){while(this.open.length)this.close();return;}
    if(this.states.length>frame.states){this.states.length=frame.states+1;this.state=this.states.pop()!;}
    this.marked.length=Math.min(this.marked.length,frame.marked);
  }
  private chain():Scope[] {
    const scopes=[...this.frames.map(frame=>frame.scope),...this.marked,...this.state.clips].filter((scope):scope is Scope=>scope!==undefined);
    scopes.sort((a,b)=>a.serial-b.serial);
    if(scopes.length>MAXIMUM_NESTING){scopes.length=MAXIMUM_NESTING;this.count("group-depth");}
    return scopes;
  }
  private scope(name:string,visible:boolean,extra:Partial<Scope>={}):Scope {return {serial:++this.serial,name,visible,opacity:1,blend:"normal",isolation:false,...extra};}
  private countLayer():void {if(++this.layers>this.limits.layers)throw new PdfRefusal("too-many-layers");}
  private countSegments(count:number):void {this.segments+=count;if(this.segments>this.limits.segments)throw new PdfRefusal("too-many-segments");}
  private nextId():string {const group=this.open.at(-1);return group?`${group.id}.${group.children.length}`:`${this.root}.${this.document!.layers.length}`;}
  private append(layer:Layer):void {const group=this.open.at(-1);if(group)group.children.push(layer);else this.document!.layers.push(layer);}
  private close():void {
    const group=this.open.pop();if(!group)return;
    const {scope,id}=group,mask=scope.clip??(scope.limit&&group.exceeded?{segments:scope.limit,evenOdd:false}:undefined);
    const base={...baseOf(id,scope.name,IDENTITY),visible:scope.visible,opacity:binary64(scope.opacity),blendMode:scope.blend};
    const members:Layer[]=[];
    let attributes:Layer["attributes"]=base.attributes;
    if(mask){
      this.countLayer();
      members.push({...baseOf(`${id}.clip`,"clip",IDENTITY),kind:"path",attributes:{fillRule:mask.evenOdd?"evenodd":"nonzero",fill:{kind:"solid",color:words([0,0,0,1])}},segments:mask.segments.map(drawingPathFromGeometry)} as Layer);
      attributes={...attributes,compositing:{mask:{mode:"clip"}}};
    }
    this.append({...base,kind:"group",attributes,isolation:scope.isolation,children:[...members,...group.children]} as Layer);
  }
  private enter(chain:Scope[],bounds:PdfBox):string {
    let shared=0;
    while(shared<this.open.length&&shared<chain.length&&this.open[shared]!.scope.serial===chain[shared]!.serial)shared++;
    while(this.open.length>shared)this.close();
    for(const scope of chain.slice(shared)){this.countLayer();this.open.push({scope,id:this.nextId(),children:[],exceeded:false});}
    for(const group of this.open){
      const limit=group.scope.limit;if(!limit)continue;
      const box=extent(limit),corners=limit.flatMap(points).every(p=>(p[0]===box[0]||p[0]===box[2])&&(p[1]===box[1]||p[1]===box[3]));
      if(!corners||bounds[0]<box[0]-1e-6||bounds[1]<box[1]-1e-6||bounds[2]>box[2]+1e-6||bounds[3]>box[3]+1e-6)group.exceeded=true;
    }
    this.countLayer();
    return this.nextId();
  }
  private gradient(name:string,matrix:Matrix,alpha:number):Ink|undefined {
    const shade=this.resources.shadings?.[name];
    if(!shade){this.count("missing-resource");return;}
    if(shade.kind!==2&&shade.kind!==3){this.count("mesh-shading");return;}
    if(shade.coords.length!==(shade.kind===2?4:6)||!shade.coords.every(Number.isFinite)){this.count("invalid-geometry");return;}
    const found=shadingStops(shade);
    if(!found?.length){this.count("colour-function");return;}
    if(!(shade.extend?.[0]&&shade.extend[1]))this.count("shading-extend");
    if(shade.bbox)this.count("shading-box");
    const stops=found.map(([offset,c]):[number,Rgba]=>[offset,[c[0],c[1],c[2],alpha]]);
    const c=shade.coords as number[];
    if(shade.kind===2)return {radial:false,coords:c,stops,matrix};
    const r0=Math.max(0,c[2]!),r1=Math.max(0,c[5]!),outer=Math.max(r0,r1);
    if(outer<=0)return {color:stops.at(-1)![1]};
    if(Math.hypot(c[3]!-c[0]!,c[4]!-c[1]!)>1e-6*outer)this.count("radial-focal");
    for(const stop of stops)stop[0]=Math.min(1,Math.max(0,(r0+stop[0]*(r1-r0))/outer));
    if(r1<r0)stops.reverse();
    const centre=r1>=r0?[c[3]!,c[4]!]:[c[0]!,c[1]!];
    return {radial:true,coords:[centre[0]!,centre[1]!,outer],stops,matrix};
  }
  private ink(colour:Colour,alpha:number):Ink|undefined {
    if(colour.space.family==="pattern"){
      if(colour.pattern===undefined)return;
      const tile=this.resources.patterns?.[colour.pattern];
      if(!tile){this.count("missing-resource");return;}
      const gray:Ink={color:[0.5,0.5,0.5,alpha]};
      if(tile.kind!==2){this.count("tiling-pattern");return gray;}
      return this.gradient(tile.shading??"",multiply(this.frames.at(-1)!.base,tile.matrix??IDENTITY),alpha)??gray;
    }
    const found=rgb(colour.space,colour.values);
    if(!found)this.count(colour.space.family==="separation"||colour.space.family==="devicen"?"colour-function":"colour-space");
    const c=found??[0,0,0];
    return {color:[c[0],c[1],c[2],alpha]};
  }
  private style(fill:boolean|undefined,stroke:boolean):Style {
    const state=this.state,filled=fill===undefined?undefined:this.ink(state.fill,state.fillAlpha),stroked=stroke?this.ink(state.stroke,state.strokeAlpha):undefined;
    return {chain:this.chain(),...(filled?{fill:{ink:filled,evenOdd:fill!}}:{}),...(stroked?{line:{ink:stroked,width:state.width,cap:state.cap,join:state.join,miter:state.miter,dash:state.dash,phase:state.phase}}:{}),ctm:state.ctm,blend:state.blend};
  }
  private resolved(ink:Ink,local:Matrix):DrawingFill {
    if(!ink.matrix)return {kind:"solid",color:words(ink.color)};
    const last:DrawingFill={kind:"solid",color:words(ink.stops.at(-1)?.[1]??[0,0,0,1])};
    const inverse=invert(local);if(!inverse)return last;
    const h=multiply(inverse,ink.matrix),stops=ink.stops.map(([offset,color])=>({offset:binary64(offset),color:words(color)})),coords=ink.coords;
    if(ink.radial){
      const c=apply(h,[coords[0]!,coords[1]!]);
      return {kind:"radialGradient",cx:binary64(c[0]),cy:binary64(c[1]),r:binary64(coords[2]!*scaleOf(h)),stops};
    }
    const dx=coords[2]!-coords[0]!,dy=coords[3]!-coords[1]!,length=dx*dx+dy*dy,determinant=h[0]*h[3]-h[1]*h[2];
    if(length===0||determinant===0)return last;
    const gx=(h[3]*dx-h[1]*dy)/determinant/length,gy=(-h[2]*dx+h[0]*dy)/determinant/length,size=gx*gx+gy*gy,from=apply(h,[coords[0]!,coords[1]!]);
    return {kind:"linearGradient",x1:binary64(from[0]),y1:binary64(from[1]),x2:binary64(from[0]+gx/size),y2:binary64(from[1]+gy/size),stops};
  }
  /** 🖌️ Places one painted geometry, `geometry` mapping its points to the page; one layer unless fill and stroke need different spaces. */
  private emit(style:Style,segments:readonly PathGeometrySegment[],geometry:Matrix,name:string):void {
    const fillSpace=style.fill&&ownSpace(style.fill.ink),lineSpace=style.line&&(similar(style.ctm)?ownSpace(style.line.ink):style.ctm);
    if(style.fill&&style.line&&fillSpace&&!(lineSpace&&same(fillSpace,lineSpace))){
      this.emit({...style,line:undefined},segments,geometry,name);
      this.emit({...style,fill:undefined},segments,geometry,name);
      return;
    }
    if(!style.fill&&!style.line)return;
    const space=fillSpace??lineSpace,toPage=transformed(segments,geometry);
    if(toPage.flatMap(points).some(p=>!Number.isFinite(p[0])||!Number.isFinite(p[1]))){this.count("invalid-geometry");return;}
    const local=space??IDENTITY;
    const inverse=space&&!same(space,geometry)?invert(space):undefined;
    const placed=!space?toPage:inverse?transformed(toPage,inverse):[...segments];
    this.countSegments(placed.length);
    let stroke:DrawingStroke|undefined;
    if(style.line){
      const line=style.line,ratio=scaleOf(style.ctm)/scaleOf(local),factor=Number.isFinite(ratio)&&ratio>0?ratio:1;
      let width=line.width*factor;
      if(width===0){this.count("hairline");width=0.25;}
      const dash=line.dash.map(value=>value*factor),miter=Math.min(MAXIMUM_MITER,Math.max(1,line.miter));
      const color=line.ink.matrix?line.ink.stops[0]?.[1]??[0,0,0,1] as Rgba:line.ink.color;
      stroke={color:words(color),width:binary64(width),cap:(["butt","round","square"] as const)[line.cap],join:(["miter","round","bevel"] as const)[line.join],...(dash.some(value=>value>0)?{dash:dash.map(binary64)}:{}),...(miter!==DEFAULT_MITER?{miterLimit:binary64(miter)}:{}),...(line.phase!==0?{dashOffset:binary64(line.phase*factor)}:{}),...(line.ink.matrix?{paint:this.resolved(line.ink,local)}:{})};
    }
    const fill=style.fill&&this.resolved(style.fill.ink,local);
    const id=this.enter(style.chain,extent(toPage));
    this.append({...baseOf(id,name,local),kind:"path",blendMode:style.blend,attributes:{fillRule:style.fill?.evenOdd?"evenodd":"nonzero",...(fill?{fill}:{}),...(stroke?{stroke}:{})},segments:placed.map(drawingPathFromGeometry)} as Layer);
  }
  private flush():void {
    const glyphs=this.glyphs;if(!glyphs)return;
    this.glyphs=undefined;
    this.emit(glyphs.style,glyphs.segments,IDENTITY,clippedName(glyphs.content,"text"));
  }
  /** 🖼️ One turn of one picture: its pixels, then their PNG file, then its admission. */
  private convert():void {
    const image=this.image!;
    try{
      if(image.admission){
        const picture=image.admission.advance();
        if(!picture)return;
        const asset=assetName(picture);
        if(!this.assets.some(([held])=>held===asset))this.assets.push([asset,picture]);
        this.image=undefined;
        this.cache.set(image.key,asset);
        this.place(image.layer,asset);
      }else if(image.encoder){
        const file=image.encoder.advance();
        if(file)image.admission=new AdmissionJob(file);
      }else if(image.conversion!.advance(this.resources,PIXEL_BUDGET)){
        const [width,height]=image.layer.size,pixels=new Uint8Array(width*height*4);
        image.conversion!.pixels.forEach((pixel,at)=>pixels.set(pixel,at*4));
        image.encoder=new EncodeJob(width,height,pixels);
      }
    }catch(error){this.image=undefined;this.count(leftOut(error as Error));}
  }
  private place(placed:Placed,asset:string):void {
    const [width,height]=placed.size,corners=([[0,0],[width,0],[width,height],[0,height]] as Point[]).map(p=>({kind:"line" as const,to:apply(placed.matrix,p)}));
    const id=this.enter(placed.chain,extent(corners));
    this.append({...baseOf(id,placed.name,placed.matrix),kind:"image",opacity:binary64(placed.opacity),blendMode:placed.blend,visible:placed.visible,imageKey:asset,width:binary64(width),height:binary64(height)} as Layer);
  }
  private picture(name:string):void {
    const raster=this.resources.images?.[name];
    if(!raster){this.count("missing-resource");return;}
    let stencil:[number,number,number]=[0,0,0],key=name;
    if(raster.imageMask){
      if(this.state.fill.space.family==="pattern"){this.count("tiling-pattern");stencil=[128,128,128];}
      else {const ink=this.ink(this.state.fill,this.state.fillAlpha);if(ink&&!ink.matrix)stencil=[0,1,2].map(channel=>Math.round(Math.min(1,Math.max(0,ink.color[channel]!))*255)) as [number,number,number];}
      key=`${name} ${stencil.join(" ")}`;
    }
    const maskName=raster.softMask??raster.mask,mask=maskName===undefined?undefined:this.resources.images?.[maskName];
    if(maskName!==undefined&&(!mask||mask.encoding))this.count("soft-mask");
    if(raster.softMask!==undefined&&this.resources.images?.[raster.softMask]?.matte)this.count("matte");
    const size:[number,number]=[raster.width,raster.height],flip:Matrix=[1/Math.max(1,size[0]),0,0,-1/Math.max(1,size[1]),0,1];
    const visible=raster.ocg===undefined||(this.resources.ocgs?.[raster.ocg]?.visible??true);
    const layer:Placed={chain:this.chain(),name:clippedName(name,"image"),matrix:multiply(this.state.ctm,flip),opacity:this.state.fillAlpha,blend:this.state.blend,visible,size};
    const known=this.cache.get(key);
    if(known){this.place(layer,known);return;}
    const refused=admitRaster(raster,this.limits.imagePixels-this.pixels);
    if(refused){this.count(refused);return;}
    try{const admission=originalJpeg(raster);this.image={...admission?{admission}:{conversion:new RasterConversion(name,raster,stencil)},key,layer};this.pixels+=size[0]*size[1];}catch{this.count("image-invalid");}
  }
  private form(name:string):void {
    const form=this.resources.forms![name]!;
    if(this.frames.length>this.limits.formDepth||this.states.length>=STATE_DEPTH){this.count("form-depth");return;}
    const saved=this.states.length;
    this.states.push({...this.state,text:{...this.state.text}});
    this.state={...this.state,ctm:multiply(this.state.ctm,form.matrix??IDENTITY),text:{...this.state.text}};
    let opacity=1,blend="normal";
    if(form.transparency){
      opacity=this.state.fillAlpha;blend=this.state.blend;
      this.state.fillAlpha=1;this.state.strokeAlpha=1;this.state.blend="normal";
      if(form.knockout)this.count("knockout");
    }
    const group=form.ocg===undefined?undefined:this.resources.ocgs?.[form.ocg];
    const [x0,y0,x1,y1]=form.bbox;
    const limit=transformed(rectangle(Math.min(x0,x1),Math.min(y0,y1),Math.abs(x1-x0),Math.abs(y1-y0)),this.state.ctm);
    const scope=this.scope(group?clippedName(group.name,"form"):clippedName(name,"form"),group?.visible??true,{opacity,blend,isolation:!!(form.transparency&&form.isolated),limit});
    this.frames.push({form:name,at:0,states:saved,marked:this.marked.length,scope,base:this.state.ctm});
  }
  private colourSpace(name:string):Colour|undefined {
    const devices:Record<string,string>={DeviceGray:"gray",DeviceRGB:"rgb",DeviceCMYK:"cmyk",Pattern:"pattern"};
    const space=devices[name]?{family:devices[name]!}:this.resources.colorSpaces?.[name];
    if(!space){this.count("missing-resource");return;}
    if(space.family==="calgray"||space.family==="calrgb")this.count("calibrated-colour");
    return {space,values:initial(space)};
  }
  private intent(name:string):void {if(name!=="RelativeColorimetric")this.count("rendering-intent");}
  /** 🥞️ Both the initial tolerance 1 and the device's own, 0, leave curves as they are. */
  private flatness(value:number):void {if(value!==0&&value!==1)this.count("flatness");}
  private setDash(dash:number[],phase:number):void {
    if(dash.length>MAXIMUM_DASHES||dash.some(value=>value<0)){this.count("invalid-operator");return;}
    this.state.dash=dash;this.state.phase=phase;
  }
  private graphicsState(name:string):void {
    const entry=this.resources.extGStates?.[name];
    if(!entry){this.count("missing-resource");return;}
    const state=this.state;
    if(entry.fillAlpha!==undefined)state.fillAlpha=Math.min(1,Math.max(0,entry.fillAlpha));
    if(entry.strokeAlpha!==undefined)state.strokeAlpha=Math.min(1,Math.max(0,entry.strokeAlpha));
    if(entry.blendMode?.length){
      const found=entry.blendMode.map(mode=>BLENDS[mode]).find(Boolean);
      state.blend=found??"normal";
      if(!found)this.count("blend-mode");
    }
    if(entry.lineWidth!==undefined)state.width=Math.max(0,entry.lineWidth);
    if(entry.lineCap!==undefined)state.cap=entry.lineCap===1?1:entry.lineCap===2?2:0;
    if(entry.lineJoin!==undefined)state.join=entry.lineJoin===1?1:entry.lineJoin===2?2:0;
    if(entry.miterLimit!==undefined)state.miter=entry.miterLimit;
    if(entry.dash)this.setDash(entry.dash[0],entry.dash[1]);
    if(entry.softMask)this.count("soft-mask");
    if(entry.overprint)this.count("overprint");
    if(entry.intent!==undefined)this.intent(entry.intent);
    if(entry.flatness!==undefined)this.flatness(entry.flatness);
    const named=(value:string|undefined,...defaults:string[])=>value!==undefined&&!defaults.includes(value);
    const changes:[boolean,PdfDroppedKind][]=[
      [!!entry.smoothness,"smoothness"],[!!entry.strokeAdjust,"stroke-adjustment"],[!!entry.alphaIsShape,"alpha-is-shape"],
      [entry.textKnockout===false,"text-knockout"],[named(entry.transfer,"Identity","Default"),"transfer-function"],
      [named(entry.halftone,"Default"),"halftone"],[named(entry.blackGeneration,"Default"),"black-generation"],[named(entry.undercolorRemoval,"Default"),"undercolour-removal"],
    ];
    for(const [changed,kind] of changes)if(changed)this.count(kind);
    if(entry.font){state.text={...state.text,font:entry.font[0],size:entry.font[1]};}
  }
  private segment(segment:Exclude<PathGeometrySegment,{kind:"close"|"arc"}>):void {
    if(!this.current){this.count("invalid-geometry");return;}
    this.current=segment.to;this.path.push(segment);
  }
  private begin(to:Point):void {
    if(this.path.at(-1)?.kind==="move")this.path.pop();
    this.path.push({kind:"move",to});this.current=to;this.start=to;
  }
  private closePath():void {
    const last=this.path.at(-1)?.kind;
    if(this.current&&last!=="close"&&last!=="move"){this.path.push({kind:"close"});this.current=this.start;}
  }
  private finishPath(fill:boolean|undefined,stroke:boolean):void {
    this.flush();
    const segments=this.path;
    this.path=[];
    if(segments.at(-1)?.kind==="move")segments.pop();
    this.current=undefined;
    const geometry=this.state.ctm;
    if(drawable(segments)&&(fill!==undefined||stroke))this.emit(this.style(fill,stroke),segments,geometry,"path");
    if(this.clip!==undefined){
      const evenOdd=this.clip;this.clip=undefined;
      if(this.state.clips.length>=MAXIMUM_NESTING){this.count("group-depth");return;}
      this.countSegments(segments.length);
      this.state.clips=[...this.state.clips,this.scope("clip",true,{clip:{segments:transformed(segments,geometry),evenOdd}})];
    }
  }
  private shade(name:string):void {
    this.flush();
    const ink=this.gradient(name,this.state.ctm,this.state.fillAlpha);
    if(!ink)return;
    const area=this.state.clips.at(-1)?.clip??{segments:rectangle(0,0,this.page[0],this.page[1]),evenOdd:false};
    this.emit({chain:this.chain(),fill:{ink,evenOdd:area.evenOdd},ctm:this.state.ctm,blend:this.state.blend},area.segments,IDENTITY,"shading");
  }
  private textMove(tx:number,ty:number):void {this.lineMatrix=multiply(this.lineMatrix,[1,0,0,1,tx,ty]);this.textMatrix=this.lineMatrix;}
  private advanceText(tx:number):void {this.textMatrix=multiply(this.textMatrix,[1,0,0,1,tx,0]);}
  private show(items:readonly PdfArg[]):void {
    const face=this.resources.fonts?.[this.state.text.font];
    if(!face){this.count("missing-resource");return;}
    const text={...this.state.text},mode=text.mode>7?0:text.mode;
    if(mode>=4&&mode<7)this.count("text-clip");
    if(face.vertical)this.count("vertical-text");
    const codes=items.flatMap(item=>Array.isArray(item)?item:[]).filter((code):code is number=>typeof code==="number"&&code>=0);
    const outlined=codes.every(code=>{const glyph=face.glyphs[String(code)];return glyph!==undefined&&(glyph.space||glyph.outline!==undefined);});
    const visible=mode!==3&&mode!==7,start=this.textMatrix;
    let content="";
    const segments:PathGeometrySegment[]=[];
    for(const item of items){
      if(typeof item==="number"){this.advanceText(-item/1000*text.size*text.scale);continue;}
      if(!Array.isArray(item)){this.count("invalid-operator");continue;}
      for(const code of item){
        if(typeof code!=="number")continue;
        const glyph=face.glyphs[String(code)];
        if(!glyph){this.count("missing-resource");continue;}
        content+=glyph.text??"\ufffd";
        if(visible&&outlined&&glyph.outline){
          const em:Matrix=[text.size*text.scale,0,0,text.size,0,text.rise];
          this.countSegments(glyph.outline.length);
          segments.push(...transformed(glyph.outline,multiply(multiply(this.state.ctm,this.textMatrix),em)));
        }
        this.advanceText((glyph.width/1000*text.size+text.charSpacing+(glyph.space?text.wordSpacing:0))*text.scale);
      }
    }
    if(!visible){this.count("invisible-text");return;}
    const paint=mode%4,style=this.style(paint===0||paint===2?false:undefined,paint===1||paint===2);
    if(outlined){
      if(!drawable(segments))return;
      if(this.glyphs&&matches(this.glyphs.style,style)){this.glyphs.segments.push(...segments);this.glyphs.content+=content;}
      else {this.flush();this.glyphs={style,segments,content};}
      return;
    }
    this.flush();
    if(!content.trim()||text.size===0)return;
    this.count(face.type3?"type3-font":"font-without-outlines");
    const sign=Math.sign(text.size),size=Math.abs(text.size),matrix=multiply(multiply(this.state.ctm,start),[text.scale*sign,0,0,-sign,0,text.rise]);
    const ink=style.fill?.ink??style.line?.ink;
    if(!ink)return;
    const fill=this.resolved(ink,matrix);
    const id=this.enter(style.chain,extent([{kind:"line",to:apply(matrix,[0,-size])},{kind:"line",to:apply(matrix,[0,0])}]));
    this.append({...baseOf(id,clippedName(content,"text"),matrix),kind:"text",blendMode:style.blend,attributes:{fillRule:"nonzero",fill},x:binary64(0),y:binary64(-size),content,size:binary64(size),fontFamily:"anta"} as Layer);
  }
  private execute(operator:PdfOperator):void {
    const args=operator.args??[],op=operator.op,state=this.state;
    const invalid=()=>this.count("invalid-operator");
    const take=(count:number,use:(values:number[])=>void)=>{const values=numbers(args,count);if(values)use(values);else invalid();};
    const named=(use:(name:string)=>void)=>{const name=nameAt(args,0);if(name===undefined)invalid();else use(name);};
    const frame=this.frames.at(-1)!,floor=frame.states+(frame.form===undefined?0:1);
    switch(op){
      case "q":if(this.states.length<STATE_DEPTH)this.states.push({...state,text:{...state.text}});else invalid();break;
      case "Q":if(this.states.length>floor)this.state=this.states.pop()!;else invalid();break;
      case "cm":take(6,m=>{state.ctm=multiply(state.ctm,m as Matrix);});break;
      case "w":take(1,([w])=>{state.width=Math.max(0,w!);});break;
      case "J":take(1,([cap])=>{state.cap=cap===1?1:cap===2?2:0;});break;
      case "j":take(1,([join])=>{state.join=join===1?1:join===2?2:0;});break;
      case "M":take(1,([limit])=>{state.miter=limit!;});break;
      case "d":if(args.length===2&&Array.isArray(args[0])&&typeof args[1]==="number")this.setDash(args[0].filter((v):v is number=>typeof v==="number"),args[1]);else invalid();break;
      case "gs":named(name=>this.graphicsState(name));break;
      case "m":take(2,p=>this.begin([p[0]!,p[1]!]));break;
      case "l":take(2,p=>this.segment({kind:"line",to:[p[0]!,p[1]!]}));break;
      case "c":take(6,v=>this.segment({kind:"cubic",ctrl1:[v[0]!,v[1]!],ctrl2:[v[2]!,v[3]!],to:[v[4]!,v[5]!]}));break;
      case "v":take(4,v=>this.segment({kind:"cubic",ctrl1:this.current??[0,0],ctrl2:[v[0]!,v[1]!],to:[v[2]!,v[3]!]}));break;
      case "y":take(4,v=>this.segment({kind:"cubic",ctrl1:[v[0]!,v[1]!],ctrl2:[v[2]!,v[3]!],to:[v[2]!,v[3]!]}));break;
      case "h":this.closePath();break;
      case "re":take(4,([x,y,w,h])=>{
        if(this.path.at(-1)?.kind==="move")this.path.pop();
        this.path.push(...rectangle(x!,y!,w!,h!));this.current=[x!,y!];this.start=[x!,y!];
      });break;
      case "S":this.finishPath(undefined,true);break;
      case "s":this.closePath();this.finishPath(undefined,true);break;
      case "f":case "F":this.finishPath(false,false);break;
      case "f*":this.finishPath(true,false);break;
      case "B":this.finishPath(false,true);break;
      case "B*":this.finishPath(true,true);break;
      case "b":this.closePath();this.finishPath(false,true);break;
      case "b*":this.closePath();this.finishPath(true,true);break;
      case "n":this.finishPath(undefined,false);break;
      case "W":this.clip=false;break;
      case "W*":this.clip=true;break;
      case "CS":case "cs":named(name=>{const colour=this.colourSpace(name);if(colour){if(op==="CS")state.stroke=colour;else state.fill=colour;}});break;
      case "SC":case "SCN":case "sc":case "scn":{
        const values=args.filter((v):v is number=>typeof v==="number").slice(0,MAXIMUM_OPERANDS),pattern=args.find((v):v is string=>typeof v==="string");
        const key=op[0]==="S"?"stroke":"fill";
        state[key]={space:state[key].space,values,pattern};
        break;
      }
      case "G":case "g":case "RG":case "rg":case "K":case "k":{
        const family=op==="G"||op==="g"?"gray":op==="RG"||op==="rg"?"rgb":"cmyk",count=family==="gray"?1:family==="rgb"?3:4;
        const values=args.filter((v):v is number=>typeof v==="number"&&Number.isFinite(v));
        if(values.length!==count){invalid();break;}
        state[op[0]===op[0]!.toUpperCase()?"stroke":"fill"]={space:{family},values};
        break;
      }
      case "sh":named(name=>this.shade(name));break;
      case "Do":named(name=>{this.flush();if(this.resources.forms?.[name])this.form(name);else this.picture(name);});break;
      case "BI":named(name=>{this.flush();this.picture(name);});break;
      case "BT":this.textMatrix=IDENTITY;this.lineMatrix=IDENTITY;break;
      case "ET":this.flush();break;
      case "Tc":take(1,([v])=>{state.text.charSpacing=v!;});break;
      case "Tw":take(1,([v])=>{state.text.wordSpacing=v!;});break;
      case "Tz":take(1,([v])=>{state.text.scale=v!/100;});break;
      case "TL":take(1,([v])=>{state.text.leading=v!;});break;
      case "Ts":take(1,([v])=>{state.text.rise=v!;});break;
      case "Tr":take(1,([v])=>{state.text.mode=Math.trunc(Math.max(0,v!));});break;
      case "Tf":if(args.length===2&&typeof args[0]==="string"&&typeof args[1]==="number"){state.text.font=args[0];state.text.size=args[1];}else invalid();break;
      case "Td":take(2,([x,y])=>this.textMove(x!,y!));break;
      case "TD":take(2,([x,y])=>{state.text.leading=-y!;this.textMove(x!,y!);});break;
      case "Tm":take(6,m=>{this.textMatrix=m as Matrix;this.lineMatrix=m as Matrix;});break;
      case "T*":this.textMove(0,-state.text.leading);break;
      case "Tj":this.show(args);break;
      case "TJ":if(args.length===1&&Array.isArray(args[0]))this.show(args[0]);else invalid();break;
      case "'":this.textMove(0,-state.text.leading);this.show(args);break;
      case "\"":if(args.length===3&&typeof args[0]==="number"&&typeof args[1]==="number"){state.text.wordSpacing=args[0];state.text.charSpacing=args[1];this.textMove(0,-state.text.leading);this.show([args[2]!]);}else invalid();break;
      case "BMC":case "BDC":{
        if(this.marked.length>=MARKED_DEPTH){invalid();break;}
        let scope:Scope|undefined;
        if(op==="BDC"&&nameAt(args,0)==="OC"){
          const property=this.resources.properties?.[nameAt(args,1)??""];
          if(property?.membership)this.count("optional-content-membership");
          else {
            const group=property?.ocg===undefined?undefined:this.resources.ocgs?.[property.ocg];
            if(group)scope=this.scope(clippedName(group.name,"layer"),group.visible);else this.count("missing-resource");
          }
        }
        this.marked.push(scope);
        break;
      }
      case "EMC":if(this.marked.length>frame.marked)this.marked.pop();else invalid();break;
      case "MP":case "DP":case "BX":case "EX":break;
      case "ri":named(name=>this.intent(name));break;
      case "i":take(1,([value])=>this.flatness(value!));break;
      default:this.count("unknown-operator");
    }
  }
}
