/** 📜️ Prepared scenes become one EPSF-3.0 program (PostScript Language Level 3), byte for byte as the Rust writer. PostScript has no transparency: every scope with real transparency is composited, with all paint below it, into one opaque image and counted. */
import type {ScenePlanRead,ScenePlanNode} from "../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";
import {arcGeometry,arcPoint,type ArcGeometry,type Point} from "../../../../../../../../🧬️schema/🧮️geometry/🟦️.ts";
import {RasterSceneJob,type RasterSceneNode,type RasterSceneAsset} from "../../../../../../../../🧬️schema/🎬️scene/📷️raster/🟦️.ts";
import {resolvedSceneInput} from "../../../../../../../../🧬️schema/🎬️scene/📋️prepare/🟦️.ts";
import type {PathSegment} from "@semio-tech/framework/2d";
import type {CompositeEffect} from "@semio-tech/framework/pixels/compositing";
import {CONIC_WEDGES,ConicPathReach,PaintPathCursor,addEffectInsets,apart,conicWedge,effectRasterExtent,extendPoint,hardOutline,scaled,spread,unpainted} from "../../../../../🎟️work/📐️scope-geometry/🟦️.ts";
import type {PixelImage} from "@semio-tech/framework/pixels/editing";
import {RetainedWorkRetirement,type RetainedWorkLedger,type RetainedWorkDemand,type RetainedWorkRetirementCursor} from "../../../../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import {RetainedWorkProducerRuntime,type RetainedWorkProducerStep} from "../../../../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📈️producer/🟦️.ts";
import {BytePageWriter,type EncodedBytePages} from "../../../../../../📦️owned/📜️pages/🟦️.ts";
import {ExportTextFragment} from "../../../../../../📦️owned/📜️pages/🔤️fragment/🟦️.ts";
import {uprightMatrix,type PageImage,type PageStreamCursor,type ScenePicture} from "../../../../../../../../🧬️schema/🎬️scene/🖼️picture/🟦️.ts";
import {pdfNumber} from "../../../../📖️pdf/🔖️1.4/✳️any/🧵️write/🎟️work/🔢️number/🟦️.ts";
import type {EpsWriteLimits,EpsWriteProgress} from "./🧬️schema/🟦️.ts";
export type {EpsWriteLimits,EpsWriteProgress} from "./🧬️schema/🟦️.ts";

type Color=readonly[number,number,number,number];
type Matrix=readonly[number,number,number,number,number,number];
type Painted=Extract<ScenePlanNode["content"],{kind:"path"|"glyphs"}>;
type Fill=NonNullable<Painted["fill"]>;
type Gradient=Extract<Fill,{kind:"linearGradient"|"radialGradient"|"conicGradient"}>;
type Stops=Gradient["stops"];
type Ink={kind:"blank"}|{kind:"solid";color:Color}|{kind:"gradient"}|{kind:"conic"}|{kind:"tile";asset:number};
type Scope={node:number;clip:boolean};
type Scan={at:number;segment:number;masked:boolean;hard:boolean;bounds:number[]};
/** ✂️ The hard outlines of one clipping mask: disjoint under one winding rule, so their paths add up to the mask. */
type Clip={at:number;evenOdd:boolean;nodes:number[];boxes:number[][]};
/** ✨️ One transparent scope on its way to pixels: its node range, painted extent, raster region and placement. */
type Flat={depth:number;first:number;end:number;at:number;segment:number;member:number[];bounds:number[];effects:number;halo:number;region:number[];origin:[number,number];width:number;height:number;scale:number;nodes:RasterSceneNode[];assets:RasterSceneAsset[];image:PixelImage|null};
/** 🧩️ One transparent scope found by the planning walk: its node range, the innermost hard clip around it and the image its group will paint. */
type Flattened={end:number;clip:number;union:number[];area:number;scale:number;effects:number;halo:number;first0:number;absorbed:boolean;empty:boolean};
/** 📷️ One image being written as three run-length colour planes: an authored asset or the raster of a transparent scope. */
type Samples={asset:number|null;masked:boolean;plane:number;at:number;column:number;carry:number[];back:Phase};
type Phase="assets"|"header"|"title"|"page"|"node"|"parent"|"scan"|"clipOpen"|"clipPath"|"clipEnd"|"extent"|"merge"|"collect"|"raster"|"data"|"rasterPlace"|"leaf"|"imageDefine"|"imageDraw"|"pass"|"style"|"dash"|"passPath"|"path"|"paint"|"shading"|"function"|"bounds"|"encode"|"reach"|"wedges"|"passEnd"|"leafEnd"|"footer"|"complete";

/** 📷️ Pixels per document unit of a rasterised scope. */
export const EPS_RASTER_RESOLUTION=2;
/** 🧮️ Largest raster of one scope; larger regions are sampled coarser. */
const MAX_RASTER_PIXELS=4194304;
const MAX_DEPTH=32,MAX_NODES=1024,MAX_ASSETS=1024,MAX_OUTLINES=64,MAX_STOPS=64,MAX_TITLE_BYTES=4096,MAX_NUMBER=1e9;
const MESH_BYTES=CONIC_WEDGES*220,SCAN_PIXELS=4096,DATA_PIXELS=2048,LINE=75,MASKED=1,PARTIAL=2;
const SCALAR="drawing.export.eps-number-limit-exceeded",OUTPUT_LIMIT="drawing.export.eps-output-byte-limit-exceeded",WORK_LIMIT="drawing.export.eps-work-limit-exceeded",TITLE_LIMIT="drawing.export.eps-title-limit-exceeded",DEPTH_LIMIT="drawing.export.eps-scope-depth-exceeded",STOP_LIMIT="drawing.export.eps-gradient-stop-limit-exceeded",MESH_LIMIT="drawing.export.eps-conic-mesh-limit-exceeded",IMAGE_LIMIT="drawing.export.eps-embedded-image-limit-exceeded",RASTER_LIMIT="drawing.export.eps-rasterised-scope-limit-exceeded",RASTER_REFUSED="drawing.export.eps-rasterised-scope-refused",MISSING_IMAGE="drawing.export.missing-authoritative-eps-image",UNRESOLVED="drawing.export.eps-unresolved-geometry";
const PLANES=["R","G","B"] as const;

const areaOf=(rect:readonly number[])=>(rect[2]!-rect[0]!)*(rect[3]!-rect[1]!);

/** 🔢️ Nine decimals, so both implementations print the same token and no line can grow past the DSC bound. */
function num(value:number):string{
 if(!(Math.abs(value)<=MAX_NUMBER))throw Error(SCALAR);
 const magnitude=Math.floor(Math.abs(value)*1e9+0.5)/1e9;
 return pdfNumber(magnitude===0?0:value<0?-magnitude:magnitude);
}
const numbers=(values:readonly number[])=>values.map(num).join(" ");
const painted=(node:ScenePlanNode):Painted|null=>node.content.kind==="path"||node.content.kind==="glyphs"?node.content:null;
const stroked=(node:ScenePlanNode)=>{const stroke=painted(node)?.stroke;return stroke&&stroke.width>0?stroke:null;};
/** 🖌️ The authored paint of one pass; a stroke without a paint keeps its plain colour. */
const source=(node:ScenePlanNode,pass:number):Fill|null=>(pass===0?painted(node)?.fill:stroked(node)?.paint)??null;
const stopsOf=(fill:Fill|null):Stops|null=>fill&&(fill.kind==="linearGradient"||fill.kind==="radialGradient"||fill.kind==="conicGradient")?fill.stops:null;
const solid=(color:Color):Ink=>color[3]>0?{kind:"solid",color}:{kind:"blank"};
function assetOf(plan:ScenePlanRead,id:string):number{for(let at=0;at<plan.assets.length;at++)if(plan.assets.at(at)!.id===id)return at;throw Error(MISSING_IMAGE);}
/** 🔢️ Stop indices in stable offset order. */
function ordered(stops:Stops):number[]{
 if(stops.length>MAX_STOPS)throw Error(STOP_LIMIT);
 const order:number[]=[];
 for(let index=0;index<stops.length;index++){let at=order.length;while(at>0&&stops.at(order[at-1]!)!.offset>stops.at(index)!.offset)at--;order.splice(at,0,index);}
 return order;
}
function resolve(plan:ScenePlanRead,node:ScenePlanNode,pass:number):Ink{
 const stroke=stroked(node);
 if(pass===1&&!stroke)return{kind:"blank"};
 const fill=source(node,pass);
 if(!fill)return pass===1&&stroke?solid(stroke.color):{kind:"blank"};
 if(fill.kind==="solid")return solid(fill.color);
 if(fill.kind==="pattern"){const asset=assetOf(plan,fill.asset);return fill.width>0&&fill.height>0?{kind:"tile",asset}:{kind:"blank"};}
 const order=ordered(fill.stops),degenerate=fill.kind==="linearGradient"?fill.x1===fill.x2&&fill.y1===fill.y2:fill.kind==="radialGradient"&&fill.r<=0;
 if(!order.length)return{kind:"blank"};
 if(order.length===1||degenerate)return solid(fill.stops.at(order[degenerate?order.length-1:0]!)!.color);
 return{kind:fill.kind==="conicGradient"?"conic":"gradient"};
}
/** 🌫️ Whether a leaf needs transparency of its own: opacity, blending or partly transparent paint or samples. */
function translucent(plan:ScenePlanRead,classes:readonly number[],node:ScenePlanNode):boolean{
 if(node.opacity<1||node.blendMode!=="normal")return true;
 if(node.content.kind==="image")return(classes[assetOf(plan,node.content.asset)]!&PARTIAL)!==0;
 for(let pass=0;pass<2;pass++){
  const ink=resolve(plan,node,pass);
  if(ink.kind==="solid"&&ink.color[3]<1)return true;
  if(ink.kind==="tile"){const paint=source(node,pass);if((classes[ink.asset]!&PARTIAL)!==0||paint?.kind==="pattern"&&(paint.opacity??1)<1)return true;}
  if(ink.kind==="gradient"||ink.kind==="conic"){const stops=stopsOf(source(node,pass))!;for(let at=0;at<stops.length;at++)if(stops.at(at)!.color[3]!==1)return true;}
 }
 return false;
}
const active=(effect:CompositeEffect|undefined):boolean=>!!effect&&(effect.blur>0||!!effect.shadow);
/** 📐️ Grows a node's painted extent by one unit of its geometry; `false` once the node is covered. */
function cover(node:ScenePlanNode,at:number,bounds:number[],cursor:PaintPathCursor):boolean{
 const content=node.content,m=node.transform;
 if(content.kind==="image"){for(const point of[[0,0],[content.width,0],[0,content.height],[content.width,content.height]] as const)extendPoint(bounds,m,point,0);return false;}
 const shape=painted(node),segment=shape&&at<shape.segments.length?shape.segments.at(at):undefined;
 if(!shape||!segment)return false;
 const stroke=shape.stroke,pad=stroke?stroke.width*Math.max(stroke.miterLimit??4,2)*Math.hypot(m[0],m[1],m[2],m[3]):0;
 cursor.extend(bounds,m,segment,pad);
 return true;
}
function inflated(node:ScenePlanNode,bounds:readonly number[]):number[]{
 const reach:[number,number,number,number]=[0,0,0,0];for(let at=0;at<node.groups.length;at++){const effect=node.groups.at(at)!.effect;if(effect)addEffectInsets(reach,effect);}
 return[bounds[0]!-reach[0],bounds[1]!-reach[1],bounds[2]!+reach[2],bounds[3]!+reach[3]];
}
function shown(node:ScenePlanNode):boolean{
 const[a,b,c,d]=node.transform;
 if(!node.visible||node.opacity<=0||a*d-b*c===0||node.content.kind==="group")return false;
 for(let at=0;at<node.groups.length;at++)if(node.groups.at(at)!.opacity<=0)return false;
 return true;
}
/** 📦️ ASCII85 of whole four-byte groups, or of the final short group, in short lines that never start a DSC comment. */
function ascii85(bytes:readonly number[],state:{column:number}):string{
 let text="";
 const glyph=(code:number)=>{if(state.column>=LINE){text+="\n";state.column=0;}if(state.column===0&&code===37){text+=" ";state.column=1;}text+=String.fromCharCode(code);state.column++;};
 for(let at=0;at<bytes.length;at+=4){
  const count=Math.min(4,bytes.length-at);
  let value=0;for(let index=0;index<4;index++)value=value*256+(index<count?bytes[at+index]!:0);
  if(count===4&&value===0){glyph(122);continue;}
  const digits=[0,0,0,0,0];for(let index=4;index>=0;index--){digits[index]=33+value%85;value=Math.floor(value/85);}
  for(let index=0;index<=count;index++)glyph(digits[index]!);
 }
 return text;
}
/** 🏃️ `/RunLengthDecode` packets of one chunk: runs of three and more repeat, the rest is literal. */
function runLength(data:Uint8Array,out:number[]):void{
 const triple=(at:number)=>at+2<data.length&&data[at]===data[at+1]&&data[at]===data[at+2];
 for(let at=0,end=0;at<data.length;at=end){
  end=at+1;
  if(triple(at)){while(end<data.length&&end-at<128&&data[end]===data[at])end++;out.push(257-(end-at),data[at]!);}
  else{while(end<data.length&&end-at<128&&!triple(end))end++;out.push(end-at-1);for(let index=at;index<end;index++)out.push(data[index]!);}
 }
}
const streamName=(asset:number|null,plane:string)=>(asset===null?"SemioRaster":`SemioImage${asset}`)+plane;
/** 🗂️ The stream name part of an imported file taken as it is. */
const FILE_PLANE="J";
/** 📑️ Paints an imported stream inside the caller's saved state: stood upright, then read by its own filter. */
function fileImage(asset:number,picture:ScenePicture,page:PageImage):string{
 const turn=uprightMatrix(picture.orientation),palette=page.palette.length;
 const space=palette?`[/Indexed /DeviceRGB ${palette/3-1} <${Array.from(page.palette,byte=>byte.toString(16).padStart(2,"0")).join("")}>]`:page.colors===1?"/DeviceGray":"/DeviceRGB";
 const decode=palette?"0 255":page.colors===1?"0 1":"0 1 0 1 0 1";
 const filter=page.filter==="dct"?" /DCTDecode filter":` << /Predictor 15 /Colors ${page.colors} /Columns ${page.width} /BitsPerComponent 8 >> /FlateDecode filter`;
 return `${turn?`[${turn.join(" ")}] concat\n`:""}${space} setcolorspace\n<< /ImageType 1 /Width ${page.width} /Height ${page.height} /BitsPerComponent 8\n/Decode [${decode}] /ImageMatrix [${page.width} 0 0 ${page.height} 0 0]\n/DataSource ${streamName(asset,FILE_PLANE)} dup 0 setfileposition${filter} >> image\n`;
}
/** 🖼️ Paints one image from its three reusable plane streams, rewound each time, or from its imported stream. */
const imageOf=(asset:number|null,width:number,height:number,masked:boolean,picture?:ScenePicture)=>asset!==null&&picture?.page?fileImage(asset,picture,picture.page):`<< /ImageType ${masked?4:1} /Width ${width} /Height ${height} /BitsPerComponent 8\n/Decode [0 1 0 1 0 1] /ImageMatrix [${width} 0 0 ${height} 0 0]${masked?" /MaskColor [255 0 255]":""} /MultipleDataSources true\n/DataSource [\n${PLANES.map(plane=>`${streamName(asset,plane)} dup 0 setfileposition /RunLengthDecode filter\n`).join("")}] >> image\n`;
/** 🏷️ One DSC title line with escaped bytes and where the next line starts. */
function titleLine(title:Uint8Array,from:number):[string,number]{
 let text=from===0?"%%Title: (":"%%+ (",at=from,written=0;
 while(at<title.length&&written<200){
  const byte=title[at]!,escaped=byte===40||byte===41||byte===92?"\\"+String.fromCharCode(byte):byte>=32&&byte<=126?String.fromCharCode(byte):"\\"+byte.toString(8).padStart(3,"0");
  text+=escaped;written+=escaped.length;at++;
 }
 return[text+")\n",at];
}

/** 🖨️ Resumable EPS writer under the caller's work grant: progress, cancellation and typed refusals. */
export class EpsWriteJob{
 #pageCursor:PageStreamCursor|null=null;#runtime=new RetainedWorkProducerRuntime();#demand:RetainedWorkDemand={copyBytes:0,capacityBytes:0,releaseBytes:0,depth:1};#output:BytePageWriter;#fragment=new ExportTextFragment();#outputOwner:EncodedBytePages|null=null;#raster:RasterSceneJob|null=null;#rasterClose:RetainedWorkRetirementCursor|null=null;
 private phase:Phase="assets";private at=0;private part=0;private asset=0;private pixel=0;private titleAt=0;private work=0;private rasterised=0;private aborted=false;private transferred=false;private failure:unknown=null;
 private classes:number[]=[];private defined=new Set<number>();private scopes:Scope[]=[];private scan:Scan={at:0,segment:0,masked:false,hard:true,bounds:unpainted()};private clip:Clip={at:0,evenOdd:false,nodes:[],boxes:[]};private flat:Flat|null=null;private samples:Samples|null=null;
 private planning=false;private flattened:Flattened[]=[];private planAt=0;private quantum=1;private pass=0;private ink:Ink={kind:"blank"};private stops:number[]=[];private spans:[number,number,number,number][]=[];private reach=0;private conicPathReach=new ConicPathReach();private paintPathCursor=new PaintPathCursor();
 private penX=0;private penY=0;private startX=0;private startY=0;private open=false;private arc:ArcGeometry|null=null;private arcPiece=0;private arcPieces=0;private arcToX=0;private arcToY=0;private pathNode=0;private pathMap:Matrix|null=null;private pathBack:Phase="paint";
 private plan:ScenePlanRead|null;private readonly limits:EpsWriteLimits;private title:Uint8Array;
 private readonly merging:boolean;
 constructor(plan:ScenePlanRead|null,limits:EpsWriteLimits,title="",options:{mergeRasters?:boolean}={}){
  this.merging=options.mergeRasters??true;this.plan=plan;this.limits=limits;this.title=new TextEncoder().encode(title);this.#output=new BytePageWriter(limits.maxOutputBytes);
  if(this.title.length>MAX_TITLE_BYTES)this.failure=Error(TITLE_LIMIT);
  else if(plan===null||plan.nodes.length>MAX_NODES||plan.assets.length>MAX_ASSETS||!limits.viewBox.every(value=>Math.abs(value)<=MAX_NUMBER)||!(limits.viewBox[2]>0&&limits.viewBox[3]>0)||!Number.isSafeInteger(limits.maxOutputBytes)||limits.maxOutputBytes<64||limits.maxOutputBytes>67108864||!Number.isSafeInteger(limits.maxWork)||limits.maxWork<1||limits.maxWork>1e9)this.failure=Error("Invalid EPS writer limits");
 }
 lastTurnWork(){return this.#runtime.lastTurnWork();}lastTurnSemanticWork(){return this.#runtime.lastTurnSemanticWork();}
 nextWorkDemand(){return this.#demand;}failurePending(){return this.failure!==null||this.#raster?.failurePending()===true;}
 settlementPending(){return this.#raster?.settlementPending()===true||this.#rasterClose!==null||this.#fragment.settlementPending()||this.phase==="complete"&&!this.#fragment.active();}
 private progress():EpsWriteProgress{const owner=this.#outputOwner,phase=this.phase,stage=owner!==null?"complete":phase==="assets"?"assets":phase==="header"||phase==="title"||phase==="page"?"header":phase==="node"||phase==="parent"||phase==="scan"?"node":phase.startsWith("clip")?"clip":phase==="extent"||phase==="merge"||phase==="collect"||phase.startsWith("raster")?"raster":phase==="data"||phase.startsWith("image")?"image":phase==="footer"||phase==="complete"?phase:"paint";return{phase:stage,nodes:this.at,bytes:owner===null?this.#output.byteLength:owner.byteLength,work:this.work,rasterised:this.rasterised,done:owner!==null};}
 private emit(value:string,c:RetainedWorkProducerStep):boolean{return value.length===0||this.#fragment.stage(value,c);}
 private pending(c:RetainedWorkProducerStep):boolean{if(!this.#fragment.active())return false;if(this.#output.byteLength===this.limits.maxOutputBytes&&!this.#fragment.settlementPending())throw Error(OUTPUT_LIMIT);return this.#fragment.advance(this.#output,c);}
 private node(at=this.at):ScenePlanNode{const node=this.plan!.nodes.at(at);if(node===undefined)throw Error("EPS node absent");return node;}
 private step(c:RetainedWorkProducerStep):void{
  if(this.pending(c))return;
  if(this.phase==="complete"){const value=this.#output.publish(c.work,c.retainedTurn);if(value!==null)this.#outputOwner=value;return;}
  if(this.#rasterClose!==null){let done=false;try{done=this.#rasterClose.advance(1,c.work).done;}finally{c.retainedTurn.commitActualWork(this.#rasterClose.lastTurnWork());}if(!done||c.hasActualWork())return;this.#rasterClose=null;c.commitControlWork();return;}
  if(this.#raster!==null){if(c.advanceChild(this.batched(this.#raster)).done){const moved=this.#raster.intoRetirement();this.#raster=null;this.#rasterClose=moved.job;this.flat!.image=moved.output!;this.samples={asset:null,masked:true,plane:0,at:0,column:0,carry:[],back:"rasterPlace"};this.phase="data";}return;}
  const phase=this.phase;
  const advanced=phase==="assets"?this.assetStep():phase==="header"||phase==="title"||phase==="page"||phase==="footer"?this.documentStep(c):phase==="node"||phase==="parent"||phase==="scan"||phase==="clipOpen"||phase==="clipPath"||phase==="clipEnd"?this.scopeStep(c):phase==="extent"||phase==="merge"||phase==="collect"||phase==="rasterPlace"?this.rasterStep(c):phase==="data"?this.dataStep(c):this.paintStep(c);
  if(!advanced)return;
  if(!c.hasActualWork())c.commitSemanticWork();else c.postSemanticWork();
 }
 /** 🚚️ Hands the painter the caller's whole quantum, so one job turn carries many painter turns. */
 private batched(raster:RasterSceneJob){const items=Math.min(this.quantum,4096);return{advance:(_:number,work:RetainedWorkLedger)=>raster.advance(items,work),lastTurnWork:()=>raster.lastTurnWork(),lastTurnSemanticWork:()=>raster.lastTurnSemanticWork(),settlementPending:()=>raster.settlementPending(),failurePending:()=>raster.failurePending()};}
 private assetStep():boolean{
  if(this.asset===this.plan!.assets.length){this.phase="header";return true;}
  const image=this.plan!.assets.at(this.asset)!.image,total=image.width*image.height;
  let found=this.classes[this.asset]??0;
  for(let at=this.pixel;at<Math.min(total,this.pixel+SCAN_PIXELS);at++){const alpha=image.pixels[at*4+3]!;found|=alpha===0?MASKED:alpha===255?0:PARTIAL;}
  this.classes[this.asset]=found;this.pixel+=SCAN_PIXELS;
  if(this.pixel>=total){this.pixel=0;this.asset++;}
  return true;
 }
 private documentStep(c:RetainedWorkProducerStep):boolean{
  const[x,y,width,height]=this.limits.viewBox;
  if(this.phase==="header"){if(!this.emit("%!PS-Adobe-3.0 EPSF-3.0\n%%Creator: semio draw\n",c))return false;this.phase="title";}
  else if(this.phase==="title"){
   if(this.titleAt<this.title.length){const[text,next]=titleLine(this.title,this.titleAt);if(!this.emit(text,c))return false;this.titleAt=next;}
   else{if(!this.emit(`%%BoundingBox: 0 0 ${num(Math.ceil(width))} ${num(Math.ceil(height))}\n%%HiResBoundingBox: 0 0 ${num(width)} ${num(height)}\n%%LanguageLevel: 3\n%%DocumentData: Clean7Bit\n%%Pages: 1\n%%EndComments\n%%BeginProlog\n%%EndProlog\n`,c))return false;this.phase="page";}
  }else if(this.phase==="page"){if(!this.emit(`%%Page: 1 1\nsave\n32 dict begin\n0 0 ${num(width)} ${num(height)} rectclip\n[1 0 0 -1 ${num(-x)} ${num(y+height)}] concat\n`,c))return false;this.planning=true;this.phase="node";}
  else{if(!this.emit(`end\nrestore\n%%Trailer\n%%SemioRasterisedScopes: ${this.rasterised}\n%%EOF\n`,c))return false;this.phase="complete";}
  return true;
 }
 private closeScope(c:RetainedWorkProducerStep):boolean{if(!this.planning&&this.scopes.at(-1)!.clip&&!this.emit("grestore\n",c))return false;this.scopes.pop();return true;}
 /** ✨️ While planning, measures a transparent scope; while writing, paints its group's image or leaves it to a later one. */
 private flatten(depth:number):void{
  const flat:Flat={depth,first:this.at,end:this.at,at:this.at,segment:0,member:unpainted(),bounds:unpainted(),effects:0,halo:0,region:unpainted(),origin:[0,0],width:0,height:0,scale:EPS_RASTER_RESOLUTION,nodes:[],assets:[],image:null};
  if(this.planning){this.flat=flat;this.phase="extent";return;}
  const record=this.flattened[this.planAt++]!;
  if(record.empty||record.absorbed){this.at=record.end;this.phase="node";return;}
  const extent=effectRasterExtent(record.union,this.limits.viewBox,EPS_RASTER_RESOLUTION,MAX_RASTER_PIXELS,record.effects,record.halo);if(!extent)throw Error(RASTER_REFUSED);
  const {scale:k,origin,width,height}=extent;
  flat.end=record.end;flat.at=0;flat.scale=k;flat.origin=origin;flat.width=width;flat.height=height;
  flat.region=[flat.origin[0]/k,flat.origin[1]/k,(flat.origin[0]+flat.width)/k,(flat.origin[1]+flat.height)/k];
  if(this.#output.byteLength+Math.floor(flat.width*flat.height*15/256)>this.limits.maxOutputBytes)throw Error(RASTER_LIMIT);
  this.flat=flat;this.phase="collect";
 }
 /** 🧲️ Moves one earlier overlapping image into the newest scope's, when the joint rectangle costs no more than both, keeps their resolution and no hard clip would cut the earlier one. */
 private mergeStep():boolean{
  const record=this.flattened.at(-1)!;
  if(this.merging&&!record.empty)for(const earlier of this.flattened){
   if(earlier===record||earlier.empty||earlier.absorbed||apart(earlier.union,record.union)||earlier.first0<record.clip)continue;
   const union=[Math.min(earlier.union[0]!,record.union[0]!),Math.min(earlier.union[1]!,record.union[1]!),Math.max(earlier.union[2]!,record.union[2]!),Math.max(earlier.union[3]!,record.union[3]!)],area=areaOf(union),scale=Math.max(earlier.scale,record.scale);
   const effects=Math.max(earlier.effects,record.effects),halo=Math.max(earlier.halo,record.halo),extent=effectRasterExtent(union,this.limits.viewBox,EPS_RASTER_RESOLUTION,MAX_RASTER_PIXELS,effects,halo);
   if(area>earlier.area+record.area||!extent||extent.scale<scale)continue;
   record.effects=effects;record.halo=halo;record.union=union;record.area+=earlier.area;record.scale=scale;record.first0=Math.min(record.first0,earlier.first0);earlier.absorbed=true;return true;
  }
  this.at=record.end;this.phase="node";return true;
 }
 /** 🗃️ Matches a node's ancestry against the open scopes and decides for each new group: vector, hard clip or raster. */
 private scopeStep(c:RetainedWorkProducerStep):boolean{
  switch(this.phase){
   case "node":{const node=this.plan!.nodes.at(this.at);
    if(!node){if(this.scopes.length)return this.closeScope(c);if(this.planning){this.planning=false;this.at=0;this.rasterised=this.flattened.filter(record=>!record.empty).length;}else this.phase="footer";return true;}
    if(node.content.kind==="boolean"||node.content.kind==="trace"||node.content.kind==="text")throw Error(UNRESOLVED);
    if(node.groups.length>MAX_DEPTH)throw Error(DEPTH_LIMIT);
    if(shown(node))this.phase="parent";else this.at++;
    return true;}
   case "parent":{const node=this.node();let common=0;
    while(common<this.scopes.length&&common<node.groups.length&&this.node(this.scopes[common]!.node).groups.at(common)!.id===node.groups.at(common)!.id)common++;
    if(this.scopes.length>common)return this.closeScope(c);
    const depth=this.scopes.length;
    if(depth===node.groups.length){if(translucent(this.plan!,this.classes,node))this.flatten(depth);else if(this.planning){this.at++;this.phase="node";}else this.phase="leaf";return true;}
    const group=node.groups.at(depth)!,mask=group.blendMode.startsWith("mask");
    if(mask&&this.scopes.at(-1)?.clip){this.at++;this.phase="node";}
    else if(group.opacity<1||!mask&&group.blendMode!=="normal"||active(group.effect))this.flatten(depth);
    else{this.scan={at:this.at,segment:0,masked:false,hard:true,bounds:unpainted()};this.clip={at:0,evenOdd:false,nodes:[],boxes:[]};this.phase="scan";}
    return true;}
   case "scan":return this.scanStep();
   case "clipOpen":if(!this.emit(this.clip.nodes.length?"gsave\n":"gsave\nnewpath\n",c))return false;this.clip.at=0;this.phase="clipPath";return true;
   case "clipPath":if(this.clip.at<this.clip.nodes.length){const outline=this.clip.nodes[this.clip.at]!;this.clip.at++;this.startPath(outline,this.node(outline).transform,"clipPath");}else this.phase="clipEnd";return true;
   default:if(!this.emit(`${this.clip.evenOdd?"eo":""}clip\nnewpath\n`,c))return false;this.phase="parent";return true;
  }
 }
 /** 🔭️ Looks ahead through one group for its mask, one member or outline segment per turn, and decides whether it clips hard. */
 private scanStep():boolean{
  const depth=this.scopes.length,id=this.node().groups.at(depth)!.id,scan=this.scan,other=this.plan!.nodes.at(scan.at);
  if(!other||other.groups.at(depth)?.id!==id){
   if(scan.masked&&!scan.hard)this.flatten(depth);else{this.scopes.push({node:this.at,clip:scan.masked});this.phase=scan.masked&&!this.planning?"clipOpen":"parent";}
   return true;
  }
  const group=other.groups.length>depth+1?other.groups.at(depth+1)!:null;
  if(group&&group.blendMode.startsWith("mask")&&group.id===`${id}#mask`)scan.masked=true;
  if(other.visible&&other.opacity>0&&other.content.kind!=="group"&&group&&group.blendMode.startsWith("mask")&&group.id===`${id}#mask`){
   if(scan.hard&&!hardOutline(other,depth))scan.hard=false;
   if(scan.hard){
    const content=painted(other);
    if(!content){scan.at++;return true;}
    if(scan.segment<content.segments.length){if(scan.segment===0)this.paintPathCursor.reset();this.paintPathCursor.extend(scan.bounds,other.transform,content.segments.at(scan.segment)!,0);scan.segment++;return true;}
    const clip=this.clip,evenOdd=content.fillRule==="evenodd";
    if(clip.nodes.length===MAX_OUTLINES||clip.nodes.length>0&&clip.evenOdd!==evenOdd||!clip.boxes.every(box=>apart(box,scan.bounds)))scan.hard=false;else{clip.nodes.push(scan.at);clip.boxes.push(scan.bounds);clip.evenOdd=evenOdd;}
   }
   scan.segment=0;scan.bounds=unpainted();
  }
  scan.at++;return true;
 }
 private startPath(node:number,map:Matrix|null,back:Phase):void{this.part=0;this.penX=0;this.penY=0;this.startX=0;this.startY=0;this.open=false;this.arc=null;this.pathNode=node;this.pathMap=map;this.pathBack=back;this.phase="path";}
 private mapped(x:number,y:number):string{const m=this.pathMap;return m?num(m[0]*x+m[2]*y+m[4])+" "+num(m[1]*x+m[3]*y+m[5]):num(x)+" "+num(y);}
 private pathStep(c:RetainedWorkProducerStep):boolean{
  const segments=painted(this.node(this.pathNode))!.segments;
  if(this.arc){const arc=this.arc,step=arc.sweep/this.arcPieces,a=arc.start+this.arcPiece*step,z=a+step,k=4/3*Math.tan(step/4),
    d1x=-arc.radii[0]*Math.sin(a)*Math.cos(arc.rotation)-arc.radii[1]*Math.cos(a)*Math.sin(arc.rotation),d1y=-arc.radii[0]*Math.sin(a)*Math.sin(arc.rotation)+arc.radii[1]*Math.cos(a)*Math.cos(arc.rotation),
    d2x=-arc.radii[0]*Math.sin(z)*Math.cos(arc.rotation)-arc.radii[1]*Math.cos(z)*Math.sin(arc.rotation),d2y=-arc.radii[0]*Math.sin(z)*Math.sin(arc.rotation)+arc.radii[1]*Math.cos(z)*Math.cos(arc.rotation),
    end:Point=this.arcPiece+1===this.arcPieces?[this.arcToX,this.arcToY]:arcPoint(arc,(this.arcPiece+1)/this.arcPieces);
   if(!this.emit(`${this.mapped(this.penX+k*d1x,this.penY+k*d1y)} ${this.mapped(end[0]-k*d2x,end[1]-k*d2y)} ${this.mapped(end[0],end[1])} curveto\n`,c))return false;
   this.penX=end[0];this.penY=end[1];this.arcPiece++;if(this.arcPiece===this.arcPieces)this.arc=null;return true;
  }
  if(this.part>=segments.length){this.phase=this.pathBack;return true;}
  const segment=segments.at(this.part)!,implicit=segment.kind!=="move"&&segment.kind!=="close"&&!this.open;
  let text=implicit?`${this.mapped(this.penX,this.penY)} moveto\n`:"";
  let next:[number,number]|null=null,arc:ArcGeometry|null=null;
  if(segment.kind==="move"){text+=`${this.mapped(segment.to[0],segment.to[1])} moveto\n`;next=[segment.to[0],segment.to[1]];}
  else if(segment.kind==="line"){text+=`${this.mapped(segment.to[0],segment.to[1])} lineto\n`;next=[segment.to[0],segment.to[1]];}
  else if(segment.kind==="quad"){const ax=this.penX+(segment.ctrl[0]-this.penX)*2/3,ay=this.penY+(segment.ctrl[1]-this.penY)*2/3,bx=segment.to[0]+(segment.ctrl[0]-segment.to[0])*2/3,by=segment.to[1]+(segment.ctrl[1]-segment.to[1])*2/3;text+=`${this.mapped(ax,ay)} ${this.mapped(bx,by)} ${this.mapped(segment.to[0],segment.to[1])} curveto\n`;next=[segment.to[0],segment.to[1]];}
  else if(segment.kind==="cubic"){text+=`${this.mapped(segment.ctrl1[0],segment.ctrl1[1])} ${this.mapped(segment.ctrl2[0],segment.ctrl2[1])} ${this.mapped(segment.to[0],segment.to[1])} curveto\n`;next=[segment.to[0],segment.to[1]];}
  else if(segment.kind==="arc"){arc=arcGeometry([this.penX,this.penY],[Math.abs(segment.rx),Math.abs(segment.ry)],segment.rotation,segment.largeArc,segment.sweep,segment.to);if(!arc){text+=`${this.mapped(segment.to[0],segment.to[1])} lineto\n`;next=[segment.to[0],segment.to[1]];}}
  else if(this.open)text="closepath\n";
  if(!this.emit(text,c))return false;
  this.part++;
  if(implicit){this.startX=this.penX;this.startY=this.penY;this.open=true;}
  if(segment.kind==="close"){if(this.open){this.penX=this.startX;this.penY=this.startY;this.open=false;}}
  else if(segment.kind==="arc"&&arc){this.arc=arc;this.arcToX=segment.to[0];this.arcToY=segment.to[1];this.arcPiece=0;this.arcPieces=Math.max(1,Math.ceil(Math.abs(arc.sweep)/(Math.PI/2)));}
  else{this.penX=next![0];this.penY=next![1];if(segment.kind==="move"){this.startX=this.penX;this.startY=this.penY;this.open=true;}}
  return true;
 }
 /** 🧩️ Queues the three reusable plane streams of one asset; `back` resumes after them. */
 private define(asset:number,back:Phase):void{
  if(this.defined.has(asset)){this.phase=back;return;}
  const image=this.plan!.assets.at(asset)!.image;
  const page=this.plan!.assets.at(asset)!.picture?.page;
  if(this.#output.byteLength+(page?Math.floor(page.length*5/4):Math.floor(image.width*image.height*15/256))>this.limits.maxOutputBytes)throw Error(IMAGE_LIMIT);
  this.#pageCursor=page?.cursor()??null;this.defined.add(asset);this.samples={asset,masked:(this.classes[asset]!&MASKED)!==0,plane:0,at:0,column:0,carry:[],back};this.phase="data";
 }
 private dataStep(c:RetainedWorkProducerStep):boolean{
  const file=this.samples!.asset===null?undefined:this.plan!.assets.at(this.samples!.asset)!.picture?.page;
  if(file){
   const taken=this.samples!;if(!c.work.copyBytes(32))return false;const step=this.#pageCursor!.peek(DATA_PIXELS);if(step.bytes.length===0&&taken.at<file.length){step.commit();this.#pageCursor!.advanceSpan();return true;}
   const packed=[...taken.carry,...step.bytes],end=taken.at+step.bytes.length,last=end===file.length,whole=last?packed.length:packed.length-packed.length%4,state={column:taken.column};
   let text=(taken.at===0?"currentfile /ASCII85Decode filter /ReusableStreamDecode filter\n":"")+ascii85(packed.slice(0,whole),state);
   if(last)text+=`${state.column>0?"\n":""}~>\n/${streamName(taken.asset,FILE_PLANE)} exch def\n`;
   if(this.#output.byteLength+text.length>this.limits.maxOutputBytes)throw Error(IMAGE_LIMIT);if(!this.emit(text,c))return false;step.commit();this.#pageCursor!.advanceSpan();
   if(!last){taken.at=end;taken.column=state.column;taken.carry=packed.slice(whole);}else{this.#pageCursor=null;this.samples=null;this.phase=taken.back;}return true;
  }
  const samples=this.samples!,image=samples.asset===null?this.flat!.image!:this.plan!.assets.at(samples.asset)!.image,total=image.width*image.height,count=Math.min(DATA_PIXELS,total-samples.at),plane=new Uint8Array(count);
  for(let index=0;index<count;index++){
   const at=(samples.at+index)*4,a=image.pixels[at+3]!;
   let r=image.pixels[at]!,g=image.pixels[at+1]!,b=image.pixels[at+2]!;
   if(samples.asset===null&&a>0){r=Math.floor((r*a+127)/255)+255-a;g=Math.floor((g*a+127)/255)+255-a;b=Math.floor((b*a+127)/255)+255-a;}
   if(samples.masked&&a===0){r=255;g=0;b=255;}else if(samples.masked&&r===255&&g===0&&b===255)b=254;
   plane[index]=samples.plane===0?r:samples.plane===1?g:b;
  }
  const packed=[...samples.carry],state={column:samples.column},last=samples.at+count===total;
  runLength(plane,packed);
  if(last)packed.push(128);
  const whole=last?packed.length:packed.length-packed.length%4;
  let text=(samples.at===0?"currentfile /ASCII85Decode filter /ReusableStreamDecode filter\n":"")+ascii85(packed.slice(0,whole),state);
  if(last)text+=`${state.column>0?"\n":""}~>\n/${streamName(samples.asset,PLANES[samples.plane]!)} exch def\n`;
  if(this.#output.byteLength+text.length>this.limits.maxOutputBytes)throw Error(samples.asset===null?RASTER_LIMIT:IMAGE_LIMIT);
  if(!this.emit(text,c))return false;
  if(!last){samples.at+=count;samples.column=state.column;samples.carry=packed.slice(whole);}
  else if(samples.plane<2){samples.plane++;samples.at=0;samples.column=0;samples.carry=[];}
  else{this.samples=null;this.phase=samples.back;}
  return true;
 }
 /** 🍃️ Writes one opaque leaf: its image, or its fill and then its stroke. */
 private paintStep(c:RetainedWorkProducerStep):boolean{
  switch(this.phase){
   case "leaf":{const node=this.node();if(!this.emit(`gsave\n[${numbers(node.transform)}] concat\n`,c))return false;this.pass=0;this.phase=node.content.kind==="image"?"imageDefine":"pass";return true;}
   case "imageDefine":{const content=this.node().content;if(content.kind!=="image")throw Error(MISSING_IMAGE);this.asset=assetOf(this.plan!,content.asset);this.define(this.asset,"imageDraw");return true;}
   case "imageDraw":{const content=this.node().content;if(content.kind!=="image")throw Error(MISSING_IMAGE);const{width,height,crop}=content;
    if(width>0&&height>0){const source=this.plan!.assets.at(this.asset)!,image=source.picture??source.image,sx=crop?width/crop[2]:1,sy=crop?height/crop[3]:1;
     const place=crop?`0 0 ${num(width)} ${num(height)} rectclip\n${num(-crop[0]*sx)} ${num(-crop[1]*sy)} translate\n${num(image.width*sx)} ${num(image.height*sy)} scale\n`:`${num(width)} ${num(height)} scale\n`;
     if(!this.emit(`gsave\n${place}/DeviceRGB setcolorspace\n${imageOf(this.asset,image.width,image.height,(this.classes[this.asset]!&MASKED)!==0,source.picture)}grestore\n`,c))return false;}
    this.phase="leafEnd";return true;}
   case "pass":{if(this.pass>1){this.phase="leafEnd";return true;}const ink=resolve(this.plan!,this.node(),this.pass);if(ink.kind==="tile")this.define(ink.asset,"style");else if(ink.kind!=="blank")this.phase="style";else this.pass++;this.ink=ink;return true;}
   case "style":{const stroke=this.pass===0?null:stroked(this.node())!;
    const text=stroke?`gsave\n${num(stroke.width)} setlinewidth\n${{butt:0,round:1,square:2}[stroke.cap]} setlinecap\n${{miter:0,round:1,bevel:2}[stroke.join]} setlinejoin\n${stroke.join==="miter"?`${num(Math.max(stroke.miterLimit??4,1))} setmiterlimit\n`:""}[\n`:"gsave\n";
    if(!this.emit(text,c))return false;this.part=0;this.phase=stroke?"dash":"passPath";return true;}
   case "dash":{const stroke=stroked(this.node())!,dash=stroke.dash??null;let sum=0;for(let at=0;at<(dash?.length??0);at++)sum+=dash!.at(at)!;
    if(sum>0&&this.part<dash!.length){if(!this.emit(`${num(dash!.at(this.part)!)}\n`,c))return false;this.part++;return true;}
    const period=2*sum,offset=period>0?(((stroke.dashOffset??0)%period)+period)%period:0;
    if(!this.emit(`] ${num(offset)} setdash\n`,c))return false;this.phase="passPath";return true;}
   case "passPath":this.startPath(this.at,null,"paint");return true;
   case "path":return this.pathStep(c);
   case "paint":return this.inkStep(c);
   case "shading":{const fill=this.source();if(fill.kind!=="linearGradient"&&fill.kind!=="radialGradient")throw Error(UNRESOLVED);
    const order=ordered(fill.stops),stop=(index:number)=>fill.stops.at(index)!,first=order[0]!,last=order.at(-1)!,spans:[number,number,number,number][]=[];
    if(stop(first).offset>0)spans.push([0,stop(first).offset,first,first]);
    for(let at=1;at<order.length;at++){const left=order[at-1]!,right=order[at]!;if(stop(right).offset>stop(left).offset)spans.push([stop(left).offset,stop(right).offset,left,right]);}
    if(stop(last).offset<1)spans.push([stop(last).offset,1,last,last]);
    const coords=fill.kind==="linearGradient"?numbers([fill.x1,fill.y1,fill.x2,fill.y2]):`${num(fill.cx)} ${num(fill.cy)} 0 ${num(fill.cx)} ${num(fill.cy)} ${num(fill.r)}`;
    if(!this.emit(`<<\n/ShadingType ${fill.kind==="linearGradient"?2:3}\n/ColorSpace /DeviceRGB\n/Coords [${coords}]\n/Extend [true true]\n/Function <<\n/FunctionType 3\n/Domain [0 1]\n/Functions [\n`,c))return false;
    this.spans=spans;this.part=0;this.phase="function";return true;}
   case "function":{if(this.part<this.spans.length){const stops=stopsOf(this.source())!,[,,left,right]=this.spans[this.part]!,a=stops.at(left)!.color,b=stops.at(right)!.color;if(!this.emit(`<< /FunctionType 2 /Domain [0 1] /C0 [${numbers([a[0],a[1],a[2]])}] /C1 [${numbers([b[0],b[1],b[2]])}] /N 1 >>\n`,c))return false;this.part++;return true;}
    if(!this.emit("]\n/Bounds [\n",c))return false;this.part=0;this.phase="bounds";return true;}
   case "bounds":{if(this.part+1<this.spans.length){if(!this.emit(`${num(this.spans[this.part]![1])}\n`,c))return false;this.part++;return true;}if(!this.emit("]\n/Encode [\n",c))return false;this.part=0;this.phase="encode";return true;}
   case "encode":{if(this.part<this.spans.length){if(!this.emit("0 1\n",c))return false;this.part++;return true;}if(!this.emit("]\n>>\n>> shfill\n",c))return false;this.phase="passEnd";return true;}
   case "reach":{const content=painted(this.node())!,fill=this.source();if(fill.kind!=="conicGradient")throw Error(UNRESOLVED);
    if(this.part<content.segments.length){this.reach=Math.max(this.reach,this.conicPathReach.include(content.segments.at(this.part)!,fill.cx,fill.cy));this.part++;return true;}
    const pad=content.stroke?content.stroke.width*Math.max(content.stroke.miterLimit??4,1):0;this.reach=Math.max(Math.ceil(this.reach+pad),1);
    if(this.#output.byteLength+MESH_BYTES>this.limits.maxOutputBytes)throw Error(MESH_LIMIT);
    this.stops=ordered(fill.stops);this.part=0;this.phase="wedges";return true;}
   case "wedges":{if(this.part===CONIC_WEDGES){this.phase="passEnd";return true;}const fill=this.source();if(fill.kind!=="conicGradient")throw Error(UNRESOLVED);
    const{corners,color}=conicWedge([fill.cx,fill.cy],fill.angle,this.reach,this.part,fill.stops,this.stops);
    const vertices=corners.map(([x,y])=>`0 ${numbers([x,y,color[0],color[1],color[2]])}\n`).join("");
    if(!this.emit(`<< /ShadingType 4 /ColorSpace /DeviceRGB /DataSource [\n${vertices}] >> shfill\n`,c))return false;this.part++;return true;}
   case "passEnd":if(!this.emit("grestore\n",c))return false;this.pass++;this.phase="pass";return true;
   case "leafEnd":if(!this.emit("grestore\n",c))return false;this.at++;this.phase="node";return true;
   default:throw Error("EPS writer stage invalid");
  }
 }
 private source():Fill{const value=source(this.node(),this.pass);if(!value)throw Error(UNRESOLVED);return value;}
 /** 🎨️ Paints the current path with the resolved ink: a colour, an image pattern, or a shading inside the path's own area. */
 private inkStep(c:RetainedWorkProducerStep):boolean{
  const node=this.node(),ink=this.ink,even=this.pass===0&&painted(node)?.fillRule==="evenodd"?"eo":"",paint=this.pass===1?"stroke":"fill";
  if(ink.kind==="solid"){if(!this.emit(`${numbers([ink.color[0],ink.color[1],ink.color[2]])} setrgbcolor\n${even}${paint}\n`,c))return false;this.phase="passEnd";}
  else if(ink.kind==="tile"){const fill=this.source();if(fill.kind!=="pattern")throw Error(UNRESOLVED);const tile=this.plan!.assets.at(ink.asset)!,image=tile.picture??tile.image,width=num(fill.width),height=num(fill.height);
   if(!this.emit(`<< /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 ${width} ${height}]\n/XStep ${width} /YStep ${height}\n/PaintProc { pop gsave ${width} ${height} scale /DeviceRGB setcolorspace\n${imageOf(ink.asset,image.width,image.height,(this.classes[ink.asset]!&MASKED)!==0,tile.picture)}grestore } >>\n[${numbers(fill.transform)}] makepattern setpattern\n${even}${paint}\n`,c))return false;this.phase="passEnd";}
  else if(ink.kind==="gradient"||ink.kind==="conic"){if(!this.emit(`${this.pass===1?"strokepath\n":""}${even}clip\nnewpath\n`,c))return false;this.part=0;this.reach=0;this.conicPathReach.reset();this.phase=ink.kind==="conic"?"reach":"shading";}
  else throw Error(UNRESOLVED);
  return true;
 }
 /** ✨️ Carries one transparent scope to an opaque image: extent, raster input, placement; the raster child runs between them. */
 private rasterStep(c:RetainedWorkProducerStep):boolean{
  if(this.phase==="merge")return this.mergeStep();
  const flat=this.flat!;
  switch(this.phase){
   case "extent":{const first=this.node(flat.first),leaf=first.groups.length===flat.depth,member=this.plan!.nodes.at(flat.at);
    if(member&&(leaf?flat.at===flat.first:member.groups.at(flat.depth)?.id===first.groups.at(flat.depth)!.id)){
     if(flat.segment===0)this.paintPathCursor.reset();
     if(shown(member)&&cover(member,flat.segment,flat.member,this.paintPathCursor)){flat.segment++;return true;}
     if(shown(member)){let effects=0,halo=0;for(let at=0;at<member.groups.length;at++){const effect=member.groups.at(at)!.effect;if(effect){effects++;halo+=spread(effect);}}flat.effects=Math.max(flat.effects,effects);flat.halo=Math.max(flat.halo,halo);const[l,t,r,b]=inflated(member,flat.member);flat.bounds=[Math.min(flat.bounds[0]!,l!),Math.min(flat.bounds[1]!,t!),Math.max(flat.bounds[2]!,r!),Math.max(flat.bounds[3]!,b!)];}
     flat.member=unpainted();flat.segment=0;flat.at++;return true;
    }
    const[x,y,width,height]=this.limits.viewBox,rect=[Math.max(x,flat.bounds[0]!),Math.max(y,flat.bounds[1]!),Math.min(x+width,flat.bounds[2]!),Math.min(y+height,flat.bounds[3]!)],empty=!(rect[2]!>rect[0]!&&rect[3]!>rect[1]!);
    const extent=empty?null:effectRasterExtent(rect,this.limits.viewBox,EPS_RASTER_RESOLUTION,MAX_RASTER_PIXELS,flat.effects,flat.halo);if(!empty&&!extent)throw Error(RASTER_REFUSED);
    this.flattened.push({end:flat.at,clip:this.scopes.filter(scope=>scope.clip).at(-1)?.node??0,union:rect,area:empty?0:areaOf(rect),scale:extent?.scale??0,effects:flat.effects,halo:flat.halo,first0:flat.first,absorbed:false,empty});
    this.flat=null;this.phase="merge";return true;}
   case "collect":{
    if(flat.at<flat.end){const node=this.node(flat.at),drawn=node.content.kind!=="group";
     if(flat.segment===0)this.paintPathCursor.reset();
     if(drawn&&cover(node,flat.segment,flat.member,this.paintPathCursor)){flat.segment++;return true;}
     let masked=false;for(let at=0;at<node.groups.length;at++)masked||=node.groups.at(at)!.blendMode.startsWith("mask");
     if(drawn&&(masked||flat.scale<EPS_RASTER_RESOLUTION||!apart(inflated(node,flat.member),flat.region))){
      const assets={length:this.plan!.assets.length,at:(index:number)=>this.plan!.assets.at(index)},resolved=resolvedSceneInput({assets,nodes:{length:1,at:()=>node}},{width:1,height:1,origin:[0,0],tolerance:.05,maxPixels:1,maxSourceBytes:1}),own=resolved.nodes[0]!,m=own.transform,k=flat.scale;
      if(!flat.assets.length)flat.assets=[...resolved.assets];
      flat.nodes.push({...own,transform:[m[0]*k,m[1]*k,m[2]*k,m[3]*k,m[4]*k,m[5]*k],groups:own.groups.map(group=>({id:group.id,opacity:group.opacity,blendMode:group.blendMode,...(group.effect?{effect:scaled(group.effect,k)}:{})}))});
     }
     flat.member=unpainted();flat.segment=0;flat.at++;return true;
    }
    this.#raster=new RasterSceneJob({width:flat.width,height:flat.height,origin:flat.origin,tolerance:.05,maxPixels:67108864,maxSourceBytes:268439552,assets:flat.assets,nodes:flat.nodes});flat.nodes=[];this.phase="raster";return true;}
   default:{const{scale,origin,width,height}=flat;
    if(!this.emit(`gsave\n${num(origin[0]/scale)} ${num(origin[1]/scale)} translate\n${num(width/scale)} ${num(height/scale)} scale\n/DeviceRGB setcolorspace\n${imageOf(null,width,height,true)}grestore\nSemioRasterR closefile SemioRasterG closefile SemioRasterB closefile\n`,c))return false;
    this.at=flat.end;this.flat=null;this.phase="node";return true;}
  }
 }
 advance(items:number,work:RetainedWorkLedger):EpsWriteProgress{this.quantum=Number.isSafeInteger(items)&&items>0?items:1;return this.#runtime.advance(items,work,{maximumWork:this.limits.maxWork,workLimitMessage:WORK_LIMIT,validate:()=>{if(this.aborted||this.transferred)throw new DOMException("EPS writer cancelled","AbortError");if(this.failure!==null)throw this.failure;},stopped:()=>this.#outputOwner!==null,semanticWork:()=>this.work,recordSemanticWork:n=>{this.work+=n;},settlementPending:()=>this.settlementPending(),failurePending:()=>this.failurePending(),step:c=>{try{this.step(c);}catch(error){this.failure=error;throw error;}finally{this.#demand=c.work.nextDemand;}},progress:()=>this.progress()});}
 result():EncodedBytePages{if(this.aborted||this.transferred||this.failure!==null||this.#outputOwner===null)throw Error("EPS output incomplete or cancelled");return this.#outputOwner;}
 cancel():void{this.aborted=true;}
 intoRetirement():{job:RetainedWorkRetirementCursor;output:EncodedBytePages|null}{
  if(this.transferred)throw Error("EPS ownership already transferred");
  const output=!this.aborted&&this.failure===null?this.#outputOwner:null;this.transferred=true;this.aborted=true;
  const children:RetainedWorkRetirementCursor[]=[];
  if(this.#rasterClose)children.push(this.#rasterClose);if(this.#raster)children.push(this.#raster.intoRetirement().job);
  if(output===null)children.push(this.#outputOwner??this.#output.intoRetirement());
  children.push(this.#fragment.intoRetirement());
  this.#raster=null;this.#rasterClose=null;this.#outputOwner=null;this.flat=null;this.samples=null;this.#pageCursor=null;
  const job=new RetainedWorkRetirement((work,turn)=>{
   const child=children.at(-1);
   if(child){if(!child.terminalIsEmpty()){try{child.advance(1,work);}finally{turn.commitActualWork(child.lastTurnWork());}return false;}if(!work.canStep())return false;children.pop();turn.commitActualWork();return false;}
   if(this.plan!==null){if(!work.canStep())return false;this.plan=null;turn.commitActualWork();return false;}
   return true;
  });
  return{job,output};
 }
 retireOutput(output:EncodedBytePages):RetainedWorkRetirementCursor{return output;}
}
