import {ConicPathReach,PaintPathCursor,addEffectInsets,effectRasterExtent,extendPoint,unionExpanded,type EffectInsets} from "../../../../../../🎟️work/📐️scope-geometry/🟦️.ts";
import {pdfNumber} from "./🔢️number/🟦️.ts";
import {uprightMatrix,type PageImage,type PageStreamCursor,type ScenePicture} from "../../../../../../../../../🧬️schema/🎬️scene/🖼️picture/🟦️.ts";
/** 📖️ Borrowed scene geometry becomes private COS bodies and exact caller-funded PDF bytes. */
import type {ScenePlanRead,ScenePlanNode} from "../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";
import {arcGeometry,arcPoint,type ArcGeometry,type Point} from "../../../../../../../../../🧬️schema/🧮️geometry/🟦️.ts";
import type {PathSegment} from "@semio-tech/framework/2d";
import {RetainedWorkBuffer,RetainedWorkRetirement,type RetainedWorkLedger,type RetainedWorkDemand,type RetainedWorkRetirementCursor} from "../../../../../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import {RetainedWorkProducerRuntime,type RetainedWorkProducerStep} from "../../../../../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📈️producer/🟦️.ts";
import {BytePageWriter,type EncodedBytePages} from "../../../../../../../📦️owned/📜️pages/🟦️.ts";
import {ExportTextFragment} from "../../../../../../../📦️owned/📜️pages/🔤️fragment/🟦️.ts";
import {PdfObjectStore,type PdfCategory,type PdfRecord} from "./🏗️body/🟦️.ts";
import {effectSpread,type CompositeEffect} from "@semio-tech/framework/pixels/compositing";
import type {PixelImage} from "@semio-tech/framework/pixels/editing";
import {RasterSceneJob,type RasterSceneNode,type RasterSceneAsset} from "../../../../../../../../../🧬️schema/🎬️scene/📷️raster/🟦️.ts";
import {resolvedSceneInput} from "../../../../../../../../../🧬️schema/🎬️scene/📋️prepare/🟦️.ts";
import type {PdfWriteLimits,PdfWriteProgress} from "../🧬️schema/🟦️.ts";
type Color=readonly[number,number,number,number];
type Matrix=readonly[number,number,number,number,number,number];
type Painted=Extract<ScenePlanNode["content"],{kind:"path"|"glyphs"}>;
type Fill=NonNullable<Painted["fill"]>;
/** 🖌️ One resolved fill or stroke: nothing, one colour or one pattern object, with the graphics state that carries its alpha. */
type Ink={kind:0|1|2;color:Color;pattern:number;state:number};
/** 🗃️ One open transparency scope: the group it stands for and the forms its members append to. */
type Scope={node:number;level:number;form:number;mask:number;hard:boolean;luma:boolean};
/** 🏗️ The mask lookahead and the objects one opening scope owns while it is assembled. */
type Opening={step:number;scan:number;masked:boolean;hard:boolean;segment:number;bounds:number[];subtype:"Alpha"|"Luminosity";form:number;mask:number;maskState:number;top:number;shadowState:number;state:number};
/** ✂️ The hard outlines of one clipping mask: disjoint under one winding rule, so their paths add up to the mask. */
type Clip={at:number;evenOdd:boolean;nodes:number[];boxes:number[][]};
/** 📷️ The image object pair one asset is being copied into and where the writer continues afterwards. */
type Passed={readonly picture:ScenePicture;readonly page:PageImage};
type Picture={image:PixelImage;object:number;after:"next"|"paint"|"scope";luma:boolean;file?:Passed};
/** 📷️ The imported stream of an asset when the page can take it as it is; a luminance mask is computed from pixels instead. */
const passed=(asset:{readonly picture?:ScenePicture},luma:boolean):Passed|undefined=>!luma&&asset.picture?.page?{picture:asset.picture,page:asset.picture.page}:undefined;
/** 📑️ The image dictionary of a passed-on stream: a JPEG whole, or a PNG's compressed rows with their predictor and palette. */
function fileDictionary({page}:Passed):string{
 const space=page.palette.length?`[/Indexed /DeviceRGB ${page.palette.length/3-1} <${Array.from(page.palette,byte=>byte.toString(16).padStart(2,"0")).join("")}>]`:page.colors===1?"/DeviceGray":"/DeviceRGB";
 return `/Type /XObject /Subtype /Image /Width ${page.width} /Height ${page.height} /BitsPerComponent 8 /ColorSpace ${space}${page.filter==="dct"?" /Filter /DCTDecode":` /Filter /FlateDecode /DecodeParms << /Predictor 15 /Colors ${page.colors} /BitsPerComponent 8 /Columns ${page.width} >>`}`;
}
/** 🧭️ The operator that stands a stored JPEG upright inside the unit image square, whose rows run upwards in a page. */
function upright(file:Passed|undefined):string{const turn=file&&uprightMatrix(file.picture.orientation);if(!turn)return "";const [a,b,c,d,e,f]=turn;return `${numbers([a,-b,-c,d,c+e,1-d-f])} cm `;}
/** ✨️ One blurred scope on its way to pixels: its node range, painted extent and raster region. */
type Filtered={depth:number;id:string;at:number;segment:number;memberBounds:EffectInsets;reach:EffectInsets;depthWithEffects:number;sampleHalo:number;mattePresent:boolean;mattePainted:boolean;bounds:EffectInsets;nodes:RasterSceneNode[];assets:RasterSceneAsset[];origin:[number,number];width:number;height:number;scale:number;state:number};
/** 📷️ Pixels per PDF unit of a blurred scope, the one place this format needs a raster. */
export const PDF_EFFECT_RESOLUTION=2;
/** 🧮️ Largest raster of one blurred scope; larger regions are sampled coarser. Filtering holds about 40 bytes per pixel, the file 4. */
const MAX_EFFECT_PIXELS=4194304;
const MAX_OUTLINES=64;
/** 🥧️ Stream bytes of one conic mesh: 360 triangles of three 12-byte colour or 10-byte alpha vertices. */
const MESH_BYTES=360*36,ALPHA_MESH_BYTES=360*30;
const MESH_LIMIT="drawing.export.pdf-conic-mesh-limit-exceeded",IMAGE_LIMIT="drawing.export.pdf-embedded-image-limit-exceeded",EFFECT_LIMIT="drawing.export.pdf-blurred-layer-limit-exceeded";
const unpainted=():number[]=>[Infinity,Infinity,-Infinity,-Infinity];
const apart=(a:readonly number[],b:readonly number[])=>a[2]!<=b[0]!||b[2]!<=a[0]!||a[3]!<=b[1]!||b[3]!<=a[1]!;
const PAGE=3072,DEFAULT_STATE=4,RESOURCES=5,CONTENT=6,MAX_DEPTH=32,OBJECT_RESERVE=8,CONIC_WEDGES=360;
const PRIVATE=0,XOBJECT=1,STATE=2,SHADING=3,PATTERN=4;
const none=():RetainedWorkDemand=>({copyBytes:0,capacityBytes:0,releaseBytes:0,depth:1});
const nothing=():Ink=>({kind:0,color:[0,0,0,0],pattern:0,state:0});
const opening=(scan:number):Opening=>({step:0,scan,masked:false,hard:true,segment:0,bounds:unpainted(),subtype:"Alpha",form:0,mask:0,maskState:0,top:0,shadowState:0,state:0});
const blends:Record<string,string>={normal:"Normal",multiply:"Multiply",screen:"Screen",overlay:"Overlay",darken:"Darken",lighten:"Lighten",colorDodge:"ColorDodge",colorBurn:"ColorBurn",hardLight:"HardLight",softLight:"SoftLight",difference:"Difference",exclusion:"Exclusion",hue:"Hue",saturation:"Saturation",color:"Color",luminosity:"Luminosity"};
/** 🌗️ The grey a luminance mask reads from a colour, so the soft mask sees the canvas coefficients instead of the PDF ones. */
const luminance=(r:number,g:number,b:number)=>0.2126*r+0.7152*g+0.0722*b;
const gray=(value:Color,luma:boolean):Color=>{if(!luma)return value;const l=luminance(value[0],value[1],value[2]);return[l,l,l,value[3]];};
const color=(value:Color,alpha=false)=>alpha?pdfNumber(value[3]):`${pdfNumber(value[0])} ${pdfNumber(value[1])} ${pdfNumber(value[2])}`;
const numbers=(values:readonly number[])=>values.map(pdfNumber).join(" ");
const multiply=(a:Matrix,b:Matrix):Matrix=>[a[0]*b[0]+a[2]*b[1],a[1]*b[0]+a[3]*b[1],a[0]*b[2]+a[2]*b[3],a[1]*b[2]+a[3]*b[3],a[0]*b[4]+a[2]*b[5]+a[4],a[1]*b[4]+a[3]*b[5]+a[5]];
/** ✂️ Whether one mask member is a hard outline: an opaque unstroked shape that nothing fades, filters or blends. */
function hardOutline(node:ScenePlanNode,depth:number):boolean{
 const content=node.content;if((content.kind!=="path"&&content.kind!=="glyphs")||node.opacity!==1||node.blendMode!=="normal")return false;
 const own=node.groups.at(depth+1)!;if(own.blendMode!=="maskAlpha"||own.opacity!==1||own.effect)return false;
 for(let at=depth+2;at<node.groups.length;at++){const group=node.groups.at(at)!;if(group.opacity!==1||group.blendMode!=="normal"||group.effect)return false;}
 return content.fill?.kind==="solid"&&content.fill.color[3]===1&&(!content.stroke||content.stroke.width<=0);
}
const blurred=(effect:CompositeEffect|undefined):boolean=>!!effect&&(effect.blur>0||(effect.shadow?.blur??0)>0);
const scaled=(effect:CompositeEffect,scale:number):CompositeEffect=>({blur:effect.blur*scale,...(effect.shadow?{shadow:{dx:effect.shadow.dx*scale,dy:effect.shadow.dy*scale,blur:effect.shadow.blur*scale,color:effect.shadow.color}}:{})});
/** 📐️ Grows an extent by one segment's control points; arcs by their largest diameter. */
const painted=(node:ScenePlanNode):Painted|null=>node.content.kind==="path"||node.content.kind==="glyphs"?node.content:null;
/** 🗂️ Which family of turns one phase belongs to. */
const SCOPE_PHASES=new Set(["init","initStream","node","parent","scan","group","clip","call","layerState"]);
const PAINT_PHASES=new Set(["preparePaint","spans","shade","functionStart","functionPieces","functionBounds","functionEncode","pattern","maskForm","maskState","reach","wedges","tile","paintState"]);
const EFFECT_PHASES=new Set(["effectBounds","effectNodes","effectRaster","effectDraw","effectPlace"]);
const FILE_PHASES=new Set(["catalog","pages","page","resources","resourceEntries","fileHeader","objectHeader","objectData","freeChain","xref","complete"]);
export class PdfWriteJob{
 #pageCursor:PageStreamCursor|null=null;#runtime=new RetainedWorkProducerRuntime();#demand=none();#store:PdfObjectStore;#output:BytePageWriter;#fragment=new ExportTextFragment();#pendingBytes:Uint8Array|null=null;#pendingAt=0;#arcs=new RetainedWorkBuffer<ArcGeometry>(56);#arcFallback=false;#arcNeedsMove=false;#sortAt=0;#sortSwap:number|null=null;#offsetReady=false;#outputOwner:EncodedBytePages|null=null;
 private destination=0;private phase="init";private at=0;private part=0;private search=0;private work=0;private bytes=0;private object=0;private objectPage=0;private xref=0;private nextFree=0;private aborted=false;private transferred=false;private failure:unknown=null;private penX=0;private penY=0;private startX=0;private startY=0;private open=false;private arcPiece=0;private arcPieces=0;private arcToX=0;private arcToY=0;private strokePass=false;private functionAlpha=false;private resourcePart=1;private sourceAt=0;
 private next=CONTENT+1;private claims:number[]=[];private scopes:Scope[]=[];private common=0;private opening=opening(0);private clip:Clip={at:0,evenOdd:false,nodes:[],boxes:[]};private pathMap:Matrix|null=null;private images=new Map<number,number>();private pathNode=0;private pathBack="pathPaint";private pass=0;private inks:[Ink,Ink]=[nothing(),nothing()];private paintRecord=-1;private records=0;private translucent=false;private shading=0;private functionId=0;private soft=0;private reach=0;private conicPath=new ConicPathReach();private boundsPath=new PaintPathCursor();private picture:Picture|null=null;private leaf=0;private luma=false;private filtered:Filtered|null=null;#raster:RasterSceneJob|null=null;#rasterClose:RetainedWorkRetirementCursor|null=null;
 private plan:ScenePlanRead|null;private readonly limits:PdfWriteLimits;
 constructor(plan:ScenePlanRead|null,limits:PdfWriteLimits){this.plan=plan;this.limits=limits;this.#store=new PdfObjectStore(limits.maxOutputBytes);this.#output=new BytePageWriter(limits.maxOutputBytes);if(plan===null||plan.nodes.length>1024||!limits.viewBox.every(Number.isFinite)||limits.viewBox[2]<=0||limits.viewBox[3]<=0||!Number.isSafeInteger(limits.maxOutputBytes)||limits.maxOutputBytes<64||limits.maxOutputBytes>67108864||!Number.isSafeInteger(limits.maxWork)||limits.maxWork<1||limits.maxWork>1e9)this.failure=Error("Invalid PDF writer limits");}
 lastTurnWork(){return this.#runtime.lastTurnWork();}lastTurnSemanticWork(){return this.#runtime.lastTurnSemanticWork();}
 nextWorkDemand(){return this.#demand;}failurePending(){return this.failure!==null||this.#raster?.failurePending()===true;}
 settlementPending(){return this.#raster?.settlementPending()===true||this.#rasterClose!==null||this.#fragment.settlementPending()||this.#pendingBytes!==null&&this.#pendingAt===this.#pendingBytes.length||this.#arcs.length>0&&this.arcPiece===this.arcPieces&&!this.#arcNeedsMove||this.phase==="complete"&&this.#pendingBytes===null&&!this.#fragment.active();}
 private progress():PdfWriteProgress{return{phase:this.#outputOwner!==null?"complete":this.phase,nodes:this.at,bytes:this.#outputOwner===null?this.#output.byteLength:this.#outputOwner.byteLength,work:this.work,done:this.#outputOwner!==null};}
 private target():BytePageWriter{if(this.destination===0)return this.#output;const value=this.#store.object(this.destination);if(value===null)throw Error("PDF output destination absent");return value.pages;}
 private account(before:number):void{if(this.destination===0)return;const body=this.#store.object(this.destination);if(body===null)throw Error("PDF body destination absent");const delta=body.pages.byteLength-before;this.bytes+=delta;body.length=body.pages.byteLength;body.used=body.length===0||body.length%PAGE===0?PAGE:body.length%PAGE;}
 private emit(value:string|Uint8Array,c:RetainedWorkProducerStep,destination=this.destination):boolean{if(typeof value==="string"){if(!this.#fragment.stage(value,c))return false;}else{if(value.length>4096)throw Error("PDF scalar fragment exceeds capacity");this.#pendingBytes=value;this.#pendingAt=0;c.commitControlWork();}this.destination=destination;return true;}
 private pending(c:RetainedWorkProducerStep):boolean{const target=this.target();if(this.#pendingBytes!==null){if(this.#pendingAt===this.#pendingBytes.length){this.#pendingBytes=null;c.commitControlWork();return true;}if(this.destination!==0&&this.bytes===this.limits.maxOutputBytes)throw Error("PDF private body byte limit exceeded");const before=target.byteLength;if(!target.write(this.#pendingBytes[this.#pendingAt]!,c.work,c.retainedTurn))return true;this.#pendingAt++;this.account(before);c.postSemanticWork();return true;}if(this.#fragment.active()){if(this.destination!==0&&this.bytes===this.limits.maxOutputBytes&&!this.#fragment.settlementPending())throw Error("PDF private body byte limit exceeded");const before=target.byteLength;try{return this.#fragment.advance(target,c);}finally{this.account(before);}}return false;}
 private select(id:number,c:RetainedWorkProducerStep):boolean{if(this.destination===id)return true;this.destination=id;c.commitControlWork();return false;}
 private create(id:number,category:PdfCategory,c:RetainedWorkProducerStep,dict="",stream=false):boolean{return this.#store.create(id,dict,stream,category,c)&&this.select(id,c);}
 private stream(id:number,category:PdfCategory,dict:string,c:RetainedWorkProducerStep):boolean{return this.create(id,category,c,dict,true);}
 /** 🔢️ Object numbers stay claimed across the turns one operation needs. */
 private claim(slot:number):number{return this.claims[slot]??=this.next++;}
 private to(phase:string):void{this.phase=phase;this.claims=[];}
 private node():ScenePlanNode{const node=this.plan!.nodes.at(this.at);if(node===undefined)throw Error("PDF node absent");return node;}
 private paint():Painted{const content=painted(this.node());if(content===null)throw Error("PDF paint authority mismatch");return content;}
 private source():Fill{const content=this.paint(),value=this.pass===0?content.fill:content.stroke?.paint;if(!value)throw Error("PDF paint authority mismatch");return value;}
 private stops(){const fill=this.source();if(fill.kind==="solid"||fill.kind==="pattern")throw Error("PDF gradient authority mismatch");return fill.stops;}
 private record():PdfRecord{return this.#store.record(this.paintRecord);}
 private form():string{const[x,y,width,height]=this.limits.viewBox;return`/Type /XObject /Subtype /Form /FormType 1 /BBox [${numbers([x,y,x+width,y+height])}] /Resources 5 0 R /Group << /S /Transparency /CS /DeviceRGB /I true >>`;}
 private parentStream():number{return this.scopes.at(-1)?.form??CONTENT;}
 private finishPass():void{this.paintRecord=-1;if(this.pass===0){this.pass=1;this.part=0;this.to("preparePaint");}else this.to("bodyStart");}
 private resetPath():void{this.part=0;this.penX=0;this.penY=0;this.startX=0;this.startY=0;this.open=false;}
 private mapped(x:number,y:number):string{const m=this.pathMap;return m?pdfNumber(m[0]*x+m[2]*y+m[4])+" "+pdfNumber(m[1]*x+m[3]*y+m[5]):pdfNumber(x)+" "+pdfNumber(y);}
 private path(segment:PathSegment,c:RetainedWorkProducerStep):boolean{
  const prefix=segment.kind!=="move"&&segment.kind!=="close"&&!this.open?this.mapped(this.penX,this.penY)+" m\n":"";
  if(segment.kind==="arc"){if(!c.slot(this.#arcs))return false;const arc=arcGeometry([this.penX,this.penY],[Math.abs(segment.rx),Math.abs(segment.ry)],segment.rotation,segment.largeArc,segment.sweep,segment.to);this.arcToX=segment.to[0];this.arcToY=segment.to[1];this.#arcNeedsMove=prefix.length>0;if(this.#arcNeedsMove){this.startX=this.penX;this.startY=this.penY;this.open=true;}this.arcPiece=0;this.arcPieces=arc===null?0:Math.max(1,Math.ceil(Math.abs(arc.sweep)/(Math.PI/2)));this.#arcFallback=arc===null;if(arc!==null){c.push(this.#arcs,arc);c.postSemanticWork();}else c.commitSemanticWork();return true;}
  let value="";if(segment.kind==="move"||segment.kind==="line")value=prefix+this.mapped(segment.to[0],segment.to[1])+(segment.kind==="move"?" m\n":" l\n");else if(segment.kind==="quad"){const ax=this.penX+(segment.ctrl[0]-this.penX)*2/3,ay=this.penY+(segment.ctrl[1]-this.penY)*2/3,bx=segment.to[0]+(segment.ctrl[0]-segment.to[0])*2/3,by=segment.to[1]+(segment.ctrl[1]-segment.to[1])*2/3;value=prefix+this.mapped(ax,ay)+" "+this.mapped(bx,by)+" "+this.mapped(segment.to[0],segment.to[1])+" c\n";}else if(segment.kind==="cubic")value=prefix+this.mapped(segment.ctrl1[0],segment.ctrl1[1])+" "+this.mapped(segment.ctrl2[0],segment.ctrl2[1])+" "+this.mapped(segment.to[0],segment.to[1])+" c\n";else if(this.open)value="h\n";
  if(value&&!this.emit(value,c))return false;if(prefix){this.startX=this.penX;this.startY=this.penY;this.open=true;}if(segment.kind==="close"){if(this.open){this.penX=this.startX;this.penY=this.startY;this.open=false;}}else{this.penX=segment.to[0];this.penY=segment.to[1];if(segment.kind==="move"){this.startX=this.penX;this.startY=this.penY;this.open=true;}}if(c.hasActualWork())c.postSemanticWork();else c.commitSemanticWork();return true;
 }
 private arcStep(c:RetainedWorkProducerStep):void{if(this.#arcNeedsMove){if(!this.emit(this.mapped(this.penX,this.penY)+" m\n",c))return;this.#arcNeedsMove=false;c.postSemanticWork();return;}if(this.#arcFallback){if(!this.emit(this.mapped(this.arcToX,this.arcToY)+" l\n",c))return;this.penX=this.arcToX;this.penY=this.arcToY;this.#arcFallback=false;c.postSemanticWork();return;}if(this.arcPiece===this.arcPieces){c.pop(this.#arcs);return;}const arc=this.#arcs.at(0)!,step=arc.sweep/this.arcPieces,a=arc.start+this.arcPiece*step,z=a+step,k=4/3*Math.tan(step/4),d1x=-arc.radii[0]*Math.sin(a)*Math.cos(arc.rotation)-arc.radii[1]*Math.cos(a)*Math.sin(arc.rotation),d1y=-arc.radii[0]*Math.sin(a)*Math.sin(arc.rotation)+arc.radii[1]*Math.cos(a)*Math.cos(arc.rotation),d2x=-arc.radii[0]*Math.sin(z)*Math.cos(arc.rotation)-arc.radii[1]*Math.cos(z)*Math.sin(arc.rotation),d2y=-arc.radii[0]*Math.sin(z)*Math.sin(arc.rotation)+arc.radii[1]*Math.cos(z)*Math.cos(arc.rotation),end:Point=this.arcPiece+1===this.arcPieces?[this.arcToX,this.arcToY]:arcPoint(arc,(this.arcPiece+1)/this.arcPieces),x1=this.penX+k*d1x,y1=this.penY+k*d1y,x2=end[0]-k*d2x,y2=end[1]-k*d2y;if(!this.emit(this.mapped(x1,y1)+" "+this.mapped(x2,y2)+" "+this.mapped(end[0],end[1])+" c\n",c))return;this.penX=end[0];this.penY=end[1];this.arcPiece++;c.postSemanticWork();}
 private step(c:RetainedWorkProducerStep):void{
  if(this.pending(c))return;
  if(this.phase==="complete"){const value=this.#output.publish(c.work,c.retainedTurn);if(value!==null)this.#outputOwner=value;return;}
  if(this.#sortAt>0){this.sort(c);return;}
  if(!FILE_PHASES.has(this.phase)&&!this.#store.reserve(this.next+OBJECT_RESERVE,c))return;
  if(this.#raster!==null||this.#rasterClose!==null){this.rasterStep(c);return;}
  const advanced=SCOPE_PHASES.has(this.phase)?this.scopeStep(c):this.phase==="effectPlace"?this.place(c):EFFECT_PHASES.has(this.phase)?this.effectStep(c):PAINT_PHASES.has(this.phase)?this.paintStep(c):FILE_PHASES.has(this.phase)?this.fileStep(c):this.leafStep(c);
  if(!advanced)return;
  if(!c.hasActualWork())c.commitSemanticWork();else c.postSemanticWork();
 }
 private sort(c:RetainedWorkProducerStep):void{const stops=this.stops(),values=this.record().stops,left=values.at(this.#sortAt-1)!,right=values.at(this.#sortAt)!;if(this.#sortSwap!==null){if(!c.write(values,this.#sortAt,this.#sortSwap))return;this.#sortSwap=null;this.#sortAt--;c.postSemanticWork();return;}if(stops.at(left)!.offset>stops.at(right)!.offset){if(!c.write(values,this.#sortAt-1,right))return;this.#sortSwap=left;c.postSemanticWork();return;}this.#sortAt=0;c.commitSemanticWork();}
 /** 🗃️ Matches a node's ancestry against the open scopes and opens transparency groups, clips and soft masks. */
 private scopeStep(c:RetainedWorkProducerStep):boolean|void{
  const[x,y,,height]=this.limits.viewBox;
  switch(this.phase){
   case "init":if(!this.create(DEFAULT_STATE,STATE,c))return;if(!this.emit("<< /Type /ExtGState /ca 1 /CA 1 /BM /Normal >>",c))return;this.to("initStream");return true;
   case "initStream":if(!this.stream(CONTENT,PRIVATE,"",c))return;if(!this.emit(`q 1 0 0 -1 ${pdfNumber(-x)} ${pdfNumber(y+height)} cm\n`,c))return;this.to("node");return true;
   case "node":{const n=this.plan!.nodes.at(this.at);if(!n){if(!this.emit("Q\n",c,CONTENT))return;this.scopes.length=0;this.to("catalog");return true;}if(n.content.kind==="boolean"||n.content.kind==="trace"||n.content.kind==="text")throw Error("PDF requires resolved authored geometry");if(n.groups.length>MAX_DEPTH)throw Error("drawing.export.pdf-scope-depth-exceeded");if(!n.visible||n.opacity<=0||n.content.kind==="group"){this.at++;return true;}this.common=0;this.to("parent");return true;}
   case "parent":{const n=this.node();if(this.common<this.scopes.length&&this.common<n.groups.length){const scope=this.scopes[this.common]!;if(this.plan!.nodes.at(scope.node)!.groups.at(scope.level)!.id===n.groups.at(this.common)!.id){this.common++;return true;}}this.scopes.length=this.common;const depth=this.scopes.length;if(depth===n.groups.length)this.to("call");else if(n.groups.at(depth)!.blendMode.startsWith("mask")&&this.scopes.at(-1)?.hard){this.at++;this.to("node");}else if(blurred(n.groups.at(depth)!.effect)){this.filtered={depth,id:n.groups.at(depth)!.id,at:this.at,segment:0,memberBounds:[Infinity,Infinity,-Infinity,-Infinity],reach:[0,0,0,0],depthWithEffects:1,sampleHalo:0,mattePresent:false,mattePainted:false,bounds:[Infinity,Infinity,-Infinity,-Infinity],nodes:[],assets:[],origin:[0,0],width:0,height:0,scale:PDF_EFFECT_RESOLUTION,state:0};this.to("effectBounds");}else{this.opening=opening(this.at);this.clip={at:0,evenOdd:false,nodes:[],boxes:[]};this.to("scan");}return true;}
   case "scan":return this.scan(c);
   case "group":return this.groupStep(c);
   case "clip":{const scope=this.scopes.at(-1)!,clip=this.clip;if(clip.at<clip.nodes.length){const node=clip.nodes[clip.at]!;if(!this.select(scope.form,c))return;clip.at++;this.resetPath();this.pathNode=node;this.pathMap=this.plan!.nodes.at(node)!.transform;this.pathBack="clip";this.to("path");return true;}if(!this.emit(`0 0 0 0 re W${clip.evenOdd?"*":""} n\n`,c,scope.form))return;this.common=this.scopes.length;this.to("parent");return true;}
   case "call":{const n=this.node(),plain=n.opacity===1&&(blends[n.blendMode]??"Normal")==="Normal";this.leaf=this.claim(0);const state=plain?DEFAULT_STATE:this.claim(1);if(!this.emit(`q /G${state} gs /X${this.leaf} Do Q\n`,c,this.parentStream()))return;this.opening.state=state;this.to("layerState");return true;}
   case "layerState":{const n=this.node(),state=this.opening.state;if(state===DEFAULT_STATE?!this.stream(this.leaf,XOBJECT,this.form(),c):!this.#store.create(this.leaf,this.form(),true,XOBJECT,c))return;if(state!==DEFAULT_STATE){if(!this.create(state,STATE,c))return;if(!this.emit(`<< /Type /ExtGState /ca ${pdfNumber(n.opacity)} /CA ${pdfNumber(n.opacity)} /BM /${blends[n.blendMode]??"Normal"} >>`,c))return;}this.luma=this.scopes.at(-1)?.luma??false;this.inks=[nothing(),nothing()];this.pass=0;this.part=0;this.paintRecord=-1;this.to("preparePaint");return true;}
  }
  return true;
 }
 /** ✨️ Collects a blurred scope one node per turn and frames the pixels it can paint on the page. */
 private effectStep(c:RetainedWorkProducerStep):boolean|void{
  const filtered=this.filtered!,first=this.node(),group=first.groups.at(filtered.depth)!,node=this.plan!.nodes.at(filtered.at),member=node&&node.groups.at(filtered.depth)?.id===filtered.id?node:null;
  switch(this.phase){
   case "effectBounds":{
    if(member){
     const matte=member.groups.at(filtered.depth+1);
     if(matte?.id===`${filtered.id}#mask`&&matte.blendMode.startsWith("mask")){
      filtered.mattePresent=true;
      filtered.mattePainted||=member.visible&&member.opacity>0&&matte.opacity>0&&member.content.kind!=="group";
     }
     if(member.visible&&member.opacity>0){
      const shape=painted(member),m=member.transform,content=member.content;
      if(filtered.segment===0){
       this.boundsPath.reset();
       filtered.memberBounds=[Infinity,Infinity,-Infinity,-Infinity];
       const stroke=shape?.stroke;
       filtered.reach.fill(stroke?stroke.width*Math.max(stroke.miterLimit??4,2)*Math.hypot(m[0],m[1],m[2],m[3]):0);
       let effects=1,halo=0;
       for(let at=filtered.depth+1;at<member.groups.length;at++){
        const effect=member.groups.at(at)!.effect;
        if(effect){addEffectInsets(filtered.reach,effect);halo+=effectSpread(effect);effects++;}
       }
       filtered.depthWithEffects=Math.max(filtered.depthWithEffects,effects);
       filtered.sampleHalo=Math.max(filtered.sampleHalo,halo);
      }
      if(shape&&filtered.segment<shape.segments.length){
       this.boundsPath.extend(filtered.memberBounds,m,shape.segments.at(filtered.segment)!,0);
       filtered.segment++;return true;
      }
      if(content.kind==="image"){
       for(const point of [[0,0],[content.width,0],[0,content.height],[content.width,content.height]] as const)extendPoint(filtered.memberBounds,m,point,0);
      }
      unionExpanded(filtered.bounds,filtered.memberBounds,filtered.reach);
     }
     filtered.at++;filtered.segment=0;return true;
    }
    if(filtered.mattePresent&&!filtered.mattePainted){this.at=filtered.at;this.filtered=null;this.to("node");return true;}
    const reach: EffectInsets=[0,0,0,0],bounds: EffectInsets=[Infinity,Infinity,-Infinity,-Infinity];
    addEffectInsets(reach,group.effect!);
    unionExpanded(bounds,filtered.bounds,reach);
    const raster=effectRasterExtent(bounds,this.limits.viewBox,PDF_EFFECT_RESOLUTION,MAX_EFFECT_PIXELS,filtered.depthWithEffects,filtered.sampleHalo+effectSpread(group.effect!));
    if(!raster){this.at=filtered.at;this.filtered=null;this.to("node");return true;}
    Object.assign(filtered,raster);
    filtered.at=this.at;
    if(this.bytes+filtered.width*filtered.height*4>this.limits.maxOutputBytes)throw Error(EFFECT_LIMIT);
    this.to("effectNodes");return true;
   }
   case "effectNodes":{if(member){if(member.content.kind!=="group"){const assets={length:this.plan!.assets.length,at:(index:number)=>this.plan!.assets.at(index)},resolved=resolvedSceneInput({assets,nodes:{length:1,at:()=>member}},{width:1,height:1,origin:[0,0],tolerance:.05,maxPixels:1,maxSourceBytes:1}),own=resolved.nodes[0]!,m=own.transform,k=filtered.scale;if(!filtered.assets.length)filtered.assets=[...resolved.assets];
       filtered.nodes.push({...own,transform:[m[0]*k,m[1]*k,m[2]*k,m[3]*k,m[4]*k,m[5]*k],groups:own.groups.slice(filtered.depth).map((entry,level)=>({id:entry.id,opacity:level?entry.opacity:1,blendMode:level?entry.blendMode:"normal" as const,...(entry.effect?{effect:scaled(entry.effect,k)}:{})}))});}filtered.at++;return true;}
    this.to("effectRaster");return true;}
   case "effectRaster":this.#raster=new RasterSceneJob({width:filtered.width,height:filtered.height,origin:filtered.origin,tolerance:.05,maxPixels:67108864,maxSourceBytes:268439552,assets:filtered.assets,nodes:filtered.nodes});return true;
   case "effectDraw":{const plain=group.opacity===1&&(blends[group.blendMode]??"Normal")==="Normal",state=plain?DEFAULT_STATE:this.claim(2);if(!plain){if(!this.create(state,STATE,c))return;if(!this.emit(`<< /Type /ExtGState /ca ${pdfNumber(group.opacity)} /CA ${pdfNumber(group.opacity)} /BM /${blends[group.blendMode]??"Normal"} >>`,c))return;}filtered.state=state;this.to("effectPlace");return true;}
  }
  return true;
 }
 /** 🖼️ Advances the raster child of a blurred scope and its retirement under the caller's turn. */
 private rasterStep(c:RetainedWorkProducerStep):void{
  if(this.#rasterClose!==null){let done=false;try{done=this.#rasterClose.advance(1,c.work).done;}finally{c.retainedTurn.commitActualWork(this.#rasterClose.lastTurnWork());}if(!done||c.hasActualWork())return;this.#rasterClose=null;c.commitControlWork();return;}
  if(c.advanceChild(this.#raster!).done){const moved=this.#raster!.intoRetirement();this.#raster=null;this.#rasterClose=moved.job;const filtered=this.filtered!,object=this.next;this.next+=2;this.picture={image:moved.output!,object,after:"scope",luma:(this.scopes.at(-1)?.luma??false)};filtered.nodes=[];this.to("effectDraw");}
 }
 private place(c:RetainedWorkProducerStep):boolean|void{const{scale,origin,width,height,state}=this.filtered!;if(!this.emit(`q /G${state} gs ${numbers([width/scale,0,0,-height/scale,origin[0]/scale,(origin[1]+height)/scale])} cm /X${this.picture!.object} Do Q\n`,c,this.parentStream()))return;this.to("imageRgb");return true;}
 /** 🔭️ Looks ahead through one group for its mask, one member or outline segment per turn, and decides whether it clips hard. */
 private scan(c:RetainedWorkProducerStep):boolean|void{
  const depth=this.scopes.length,id=this.node().groups.at(depth)!.id,open=this.opening,other=this.plan!.nodes.at(open.scan);
  if(!other||other.groups.at(depth)?.id!==id){
   open.hard&&=open.masked;
   if(open.hard&&this.clip.nodes.length===0){this.at=open.scan;this.to("node");}
   else this.to("group");
   return true;
  }
  const group=other.groups.length>depth+1?other.groups.at(depth+1)!:null;
  if(group&&group.blendMode.startsWith("mask")&&group.id===`${id}#mask`){
   open.masked=true;open.subtype=group.blendMode==="maskLuminance"?"Luminosity":"Alpha";
   if(!other.visible||other.opacity<=0||other.content.kind==="group"){open.scan++;return true;}
   if(open.hard&&!hardOutline(other,depth))open.hard=false;
   const content=painted(other);
   if(open.hard&&content){
    if(open.segment<content.segments.length){if(open.segment===0)this.boundsPath.reset();this.boundsPath.extend(open.bounds,other.transform,content.segments.at(open.segment)!,0);open.segment++;return true;}
    const clip=this.clip,evenOdd=content.fillRule==="evenodd";
    if(clip.nodes.length===MAX_OUTLINES||clip.nodes.length>0&&clip.evenOdd!==evenOdd||!clip.boxes.every(box=>apart(box,open.bounds)))open.hard=false;else{clip.nodes.push(open.scan);clip.boxes.push(open.bounds);clip.evenOdd=evenOdd;}
   }
   open.segment=0;open.bounds=unpainted();
  }
  open.scan++;return true;
 }
 /** 🧩️ Assembles one scope object per operation: content form, soft mask, native drop shadow and the invocation in the parent. */
 private groupStep(c:RetainedWorkProducerStep):boolean|void{
  const depth=this.scopes.length,n=this.node(),group=n.groups.at(depth)!,above=this.scopes.at(-1),luma=(above?.luma??false)||group.blendMode==="maskLuminance",maskScope=group.blendMode.startsWith("mask"),open=this.opening;
  if(maskScope&&above&&above.mask){this.scopes.push({node:this.at,level:depth,form:above.mask,mask:0,hard:false,luma});this.common=this.scopes.length;this.to("parent");return true;}
  const soft=open.masked&&!open.hard,shadow=group.effect?.shadow,mode=maskScope?"Normal":blends[group.blendMode]??"Normal",[x,y,width,height]=this.limits.viewBox;
  const step=(value:number)=>{open.step=value;this.claims=[];};
  switch(open.step){
   case 0:open.form=open.top=this.claim(0);if(!this.stream(open.form,XOBJECT,this.form(),c))return;step(1);return true;
   case 1:if(soft){open.mask=this.claim(0);if(!this.stream(open.mask,XOBJECT,this.form(),c))return;}step(soft&&shadow?2:shadow?4:6);return true;
   case 2:open.maskState=this.claim(0);if(!this.create(open.maskState,STATE,c))return;if(!this.emit(`<< /Type /ExtGState /SMask << /S /${open.subtype} /G ${open.mask} 0 R >> >>`,c))return;step(3);return true;
   case 3:{const id=this.claim(0);if(!this.stream(id,XOBJECT,this.form(),c))return;if(!this.emit(`q /G${open.maskState} gs /X${open.top} Do Q\n`,c))return;open.top=id;step(4);return true;}
   case 4:open.shadowState=this.claim(0);if(!this.create(open.shadowState,STATE,c))return;if(!this.emit(`<< /Type /ExtGState /ca ${pdfNumber(shadow!.color[3])} /CA ${pdfNumber(shadow!.color[3])} /BM /Normal /SMask << /S /Alpha /G ${open.top} 0 R >> >>`,c))return;step(5);return true;
   case 5:{const id=this.claim(0);if(!this.stream(id,XOBJECT,this.form(),c))return;if(!this.emit(`q 1 0 0 1 ${pdfNumber(shadow!.dx)} ${pdfNumber(shadow!.dy)} cm /G${open.shadowState} gs ${color(gray(shadow!.color,luma))} rg ${numbers([x-shadow!.dx,y-shadow!.dy,width,height])} re f Q\n/X${open.top} Do\n`,c))return;open.top=id;step(6);return true;}
   case 6:{const masked=soft&&!shadow;if(group.opacity===1&&mode==="Normal"&&!masked)open.state=DEFAULT_STATE;else{open.state=this.claim(0);if(!this.create(open.state,STATE,c))return;if(!this.emit(`<< /Type /ExtGState /ca ${pdfNumber(group.opacity)} /CA ${pdfNumber(group.opacity)} /BM /${mode}${masked?` /SMask << /S /${open.subtype} /G ${open.mask} 0 R >>`:""} >>`,c))return;}step(7);return true;}
   default:{if(!this.emit(`q /G${open.state} gs /X${open.top} Do Q\n`,c,this.parentStream()))return;const hard=open.masked&&open.hard;this.scopes.push({node:this.at,level:depth,form:open.form,mask:open.mask,hard,luma});if(hard){this.clip.at=0;this.to("clip");}else{this.common=this.scopes.length;this.to("parent");}}
  }
  return true;
 }
 /** 🖌️ Resolves the fill, then the stroke, into colours, shading patterns, conic meshes or image tiles. */
 private paintStep(c:RetainedWorkProducerStep):boolean|void{
  const[x,y,width,height]=this.limits.viewBox,alpha=this.functionAlpha,luma=this.luma;
  const solid=(value:Color):Ink=>value[3]>0?{kind:1,color:gray(value,luma),pattern:0,state:0}:nothing();
  switch(this.phase){
   case "preparePaint":{const content=painted(this.node());if(!content){this.to("bodyStart");return true;}const stroke=content.stroke&&content.stroke.width>0?content.stroke:null,fill=this.pass===0?content.fill:stroke?.paint;
    if(this.pass===1&&!stroke||this.pass===0&&!fill){this.finishPass();return true;}
    if(!fill){this.inks[1]=solid(stroke!.color);this.to("paintState");return true;}
    if(fill.kind==="solid"){this.inks[this.pass]=solid(fill.color);this.to("paintState");return true;}
    if(fill.kind==="pattern"){this.search=0;this.to("tile");return true;}
    if(fill.stops.length>64)throw Error("PDF retained paint stop capacity exceeded");
    if(this.paintRecord<0){if(this.#store.recordCount===this.records){this.#store.appendRecord(c);return;}this.paintRecord=this.records++;this.translucent=false;}
    const stops=this.record().stops;
    if(this.part<fill.stops.length){const index=this.part;if(!c.slot(stops))return;c.push(stops,index);this.translucent||=fill.stops.at(index)!.color[3]!==1;this.part++;this.#sortAt=stops.length-1;return true;}
    const degenerate=fill.kind==="linearGradient"?fill.x1===fill.x2&&fill.y1===fill.y2:fill.kind==="radialGradient"&&fill.r===0;
    if(stops.length<=1||degenerate){this.inks[this.pass]=solid(stops.length?fill.stops.at(stops.at(degenerate?stops.length-1:0)!)!.color:[0,0,0,0]);this.to("paintState");return true;}
    this.part=0;this.functionAlpha=false;if(fill.kind==="conicGradient"){this.reach=0;this.conicPath.reset();this.shading=0;this.to("reach");}else this.to("spans");return true;}
   case "spans":{const fill=this.stops(),record=this.record(),stops=record.stops;
    if(this.part===0){if(fill.at(stops.at(0)!)!.offset>0){if(!c.slot(record.spans))return;c.push(record.spans,{from:0,to:fill.at(stops.at(0)!)!.offset,left:stops.at(0)!,right:stops.at(0)!});}this.part++;return true;}
    if(this.part<stops.length){const left=stops.at(this.part-1)!,right=stops.at(this.part)!,from=fill.at(left)!.offset,to=fill.at(right)!.offset;if(to>from){if(!c.slot(record.spans))return;c.push(record.spans,{from,to,left,right});}this.part++;return true;}
    const last=stops.at(-1)!,offset=fill.at(last)!.offset;if(offset<1){if(!c.slot(record.spans))return;c.push(record.spans,{from:offset,to:1,left:last,right:last});}this.to("shade");return true;}
   case "shade":{const fill=this.source();if(fill.kind!=="linearGradient"&&fill.kind!=="radialGradient")throw Error("PDF gradient authority mismatch");const coords=fill.kind==="linearGradient"?numbers([fill.x1,fill.y1,fill.x2,fill.y2]):numbers([fill.cx,fill.cy,0,fill.cx,fill.cy,fill.r]);this.shading=this.claim(0);this.functionId=this.claim(1);if(!this.create(this.shading,SHADING,c))return;if(!this.emit(`<< /ShadingType ${fill.kind==="linearGradient"?2:3} /ColorSpace /Device${alpha?"Gray":"RGB"} /Coords [${coords}] /Function ${this.functionId} 0 R /Extend [true true] >>`,c))return;this.to("functionStart");return true;}
   case "functionStart":if(!this.create(this.functionId,PRIVATE,c))return;if(!this.emit("<< /FunctionType 3 /Domain [0 1] /Functions [",c))return;this.part=0;this.to("functionPieces");return true;
   case "functionPieces":{const fill=this.stops(),spans=this.record().spans;if(this.part<spans.length){const span=spans.at(this.part)!;if(!this.emit(`<< /FunctionType 2 /Domain [0 1] /C0 [${color(gray(fill.at(span.left)!.color,luma),alpha)}] /C1 [${color(gray(fill.at(span.right)!.color,luma),alpha)}] /N 1 >> `,c))return;this.part++;return true;}if(!this.emit("] /Bounds [",c))return;this.part=0;this.to("functionBounds");return true;}
   case "functionBounds":{const spans=this.record().spans;if(this.part<spans.length-1){if(!this.emit(`${pdfNumber(spans.at(this.part)!.to)} `,c))return;this.part++;return true;}if(!this.emit("] /Encode [",c))return;this.part=0;this.to("functionEncode");return true;}
   case "functionEncode":if(this.part<this.record().spans.length){if(!this.emit("0 1 ",c))return;this.part++;return true;}if(!this.emit("] >>",c))return;this.to(alpha?"maskForm":"pattern");return true;
   case "pattern":{const pattern=this.claim(0),n=this.node();if(!this.create(pattern,PATTERN,c))return;if(!this.emit(`<< /Type /Pattern /PatternType 2 /Shading ${this.shading} 0 R /Matrix [${numbers(n.transform)}] >>`,c))return;this.inks[this.pass]={kind:2,color:[0,0,0,0],pattern,state:0};if(!this.translucent){this.to("paintState");return true;}this.functionAlpha=true;this.part=0;if(this.source().kind==="conicGradient"){this.shading=0;this.to("wedges");}else this.to("shade");return true;}
   case "maskForm":{const[a,b,mc,d,e,f]=this.node().transform,det=a*d-b*mc,points=[[x,y],[x+width,y],[x,y+height],[x+width,y+height]].map(([px,py])=>det?[(d*(px!-e)-mc*(py!-f))/det,(-b*(px!-e)+a*(py!-f))/det]:[x,y]);const bounds=[Math.min(...points.map(p=>p[0]!)),Math.min(...points.map(p=>p[1]!)),Math.max(...points.map(p=>p[0]!)),Math.max(...points.map(p=>p[1]!))];this.soft=this.claim(0);if(!this.stream(this.soft,PRIVATE,`/Type /XObject /Subtype /Form /BBox [${numbers(bounds)}] /Resources 5 0 R /Group << /S /Transparency /CS /DeviceGray >>`,c))return;if(!this.emit(`/S${this.shading} sh\n`,c))return;this.to("maskState");return true;}
   case "maskState":{const state=this.claim(0);if(!this.create(state,STATE,c))return;if(!this.emit(`<< /Type /ExtGState /SMask << /S /Luminosity /G ${this.soft} 0 R >> >>`,c))return;this.inks[this.pass].state=state;this.to("paintState");return true;}
   case "reach":{const content=this.paint(),fill=this.source();if(fill.kind!=="conicGradient")throw Error("PDF conic authority mismatch");if(this.part<content.segments.length){this.reach=Math.max(this.reach,this.conicPath.include(content.segments.at(this.part)!,fill.cx,fill.cy));this.part++;return true;}const pad=content.stroke?content.stroke.width*Math.max(content.stroke.miterLimit??4,1):0;this.reach=Math.max(this.reach+pad,1);if(this.bytes+MESH_BYTES+(this.translucent?ALPHA_MESH_BYTES:0)>this.limits.maxOutputBytes)throw Error(MESH_LIMIT);this.part=0;this.to("wedges");return true;}
   case "wedges":return this.wedge(c);
   case "tile":{const fill=this.source();if(fill.kind!=="pattern")throw Error("PDF pattern authority mismatch");if(this.search===this.plan!.assets.length)throw Error("drawing.export.missing-authoritative-pdf-image");if(this.plan!.assets.at(this.search)!.id!==fill.asset){this.search++;return true;}const key=this.search*2+(luma?1:0),shared=this.images.get(key),image=this.plan!.assets.at(this.search)!.image,file=passed(this.plan!.assets.at(this.search)!,luma);if(shared===undefined&&this.bytes+(file?.page.length??image.width*image.height*4)>this.limits.maxOutputBytes)throw Error(IMAGE_LIMIT);let object=shared;if(object===undefined){object=this.claim(0);if(!file)this.claim(1);}const pattern=this.claim(2),matrix=multiply(this.node().transform,fill.transform);if(!this.stream(pattern,PATTERN,`/Type /Pattern /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 ${pdfNumber(fill.width)} ${pdfNumber(fill.height)}] /XStep ${pdfNumber(fill.width)} /YStep ${pdfNumber(fill.height)} /Resources 5 0 R /Matrix [${numbers(matrix)}]`,c))return;if(!this.emit(`${pdfNumber(fill.width)} 0 0 ${pdfNumber(-fill.height)} 0 ${pdfNumber(fill.height)} cm ${upright(file)}/X${object} Do\n`,c))return;this.inks[this.pass]={kind:2,color:[0,0,0,0],pattern,state:0};if(shared!==undefined){this.to("paintState");return true;}this.images.set(key,object);this.picture={image,object,after:"paint",luma,file};this.to("imageRgb");return true;}
   case "paintState":{const ink=this.inks[this.pass],paint=ink.kind===2?this.source():undefined,alpha=ink.kind===1?ink.color[3]:paint?.kind==="pattern"?paint.opacity??1:1;if(alpha!==1){const state=this.claim(0);if(!this.create(state,STATE,c))return;if(!this.emit(`<< /Type /ExtGState /ca ${pdfNumber(this.pass===0?alpha:1)} /CA ${pdfNumber(this.pass===1?alpha:1)} /BM /Normal >>`,c))return;ink.state=state;}this.finishPass();return true;}
  }
  return true;
 }
 /** 🥧️ One flat triangle of the free-form mesh per turn, one degree each, encoded as PDF 1.3 type 4 shading data. */
 private wedge(c:RetainedWorkProducerStep):boolean|void{
  const fill=this.source();if(fill.kind!=="conicGradient")throw Error("PDF conic authority mismatch");const alpha=this.functionAlpha,left=fill.cx-2*this.reach,top=fill.cy-2*this.reach,span=4*this.reach;
  if(this.shading===0){const id=this.claim(0);if(!this.stream(id,SHADING,`/ShadingType 4 /ColorSpace /Device${alpha?"Gray":"RGB"} /BitsPerCoordinate 32 /BitsPerComponent 8 /BitsPerFlag 8 /Decode [${numbers([left,left+span,top,top+span])}${alpha?" 0 1":" 0 1 0 1 0 1"}]`,c))return;this.shading=id;return true;}
  if(this.part<CONIC_WEDGES){const turn=(step:number)=>fill.angle+step/CONIC_WEDGES*(Math.PI*2),from=turn(this.part),to=turn(this.part+1),k=2*this.reach,at=(this.part+.5)/CONIC_WEDGES,order=this.record().stops;let right=0;while(right<order.length&&fill.stops.at(order.at(right)!)!.offset<=at)right++;
   let sample:Color;if(right===0)sample=fill.stops.at(order.at(0)!)!.color;else if(right===order.length)sample=fill.stops.at(order.at(right-1)!)!.color;else{const a=fill.stops.at(order.at(right-1)!)!,b=fill.stops.at(order.at(right)!)!,t=(at-a.offset)/(b.offset-a.offset);sample=[0,1,2,3].map(channel=>a.color[channel]!+(b.color[channel]!-a.color[channel]!)*t)as unknown as Color;}
   sample=gray(sample,this.luma);const components=(alpha?[sample[3]]:[sample[0],sample[1],sample[2]]).map(value=>Math.max(0,Math.min(255,Math.round(value*255)))),size=9+components.length,data=new Uint8Array(size*3),view=new DataView(data.buffer);
   [[fill.cx,fill.cy],[fill.cx+k*Math.cos(from),fill.cy+k*Math.sin(from)],[fill.cx+k*Math.cos(to),fill.cy+k*Math.sin(to)]].forEach(([px,py],vertex)=>{const base=vertex*size,place=(value:number,low:number)=>Math.max(0,Math.min(4294967295,Math.round((value-low)/span*4294967295)));view.setUint32(base+1,place(px!,left));view.setUint32(base+5,place(py!,top));data.set(components,base+9);});
   if(!this.emit(data,c))return;this.part++;return true;}
  this.to(alpha?"maskForm":"pattern");return true;
 }
 /** 🍃️ Writes one leaf's own content: fill and stroke operators or its image. */
 private leafStep(c:RetainedWorkProducerStep):boolean|void{
  switch(this.phase){
   case "bodyStart":{const n=this.node();if(!this.select(this.leaf,c))return;if(!this.emit(`q ${numbers(n.transform)} cm\n`,c))return;this.part=0;this.search=0;this.strokePass=false;this.picture=null;this.to(n.content.kind==="image"?"asset":"fill");return true;}
   case "fill":{const ink=this.inks[0];if(ink.kind===0){this.to("stroke");return true;}if(!this.emit(`q\n${ink.state?`/G${ink.state} gs `:""}${ink.kind===1?`${color(ink.color)} rg`:`/Pattern cs /P${ink.pattern} scn`}\n`,c))return;this.resetPath();this.pathNode=this.at;this.pathMap=null;this.pathBack="pathPaint";this.to("path");return true;}
   case "path":{const paint=painted(this.plan!.nodes.at(this.pathNode)!)!;if(this.#arcs.length||this.#arcFallback||this.#arcNeedsMove){this.arcStep(c);return;}if(this.part<paint.segments.length){if(this.path(paint.segments.at(this.part)!,c))this.part++;return;}this.to(this.pathBack);return true;}
   case "pathPaint":{if(this.strokePass){if(!this.emit("S\nQ\n",c))return;this.to("leafEnd");return true;}if(!this.emit(`f${this.paint().fillRule==="evenodd"?"*":""}\nQ\n`,c))return;this.to("stroke");return true;}
   case "stroke":{const ink=this.inks[1];if(ink.kind===0){this.to("leafEnd");return true;}const stroke=this.paint().stroke!;if(!this.emit(`q\n${ink.state?`/G${ink.state} gs `:""}${ink.kind===1?`${color(ink.color)} RG`:`/Pattern CS /P${ink.pattern} SCN`} ${pdfNumber(stroke.width)} w ${{butt:0,round:1,square:2}[stroke.cap]} J ${{miter:0,round:1,bevel:2}[stroke.join]} j${stroke.join==="miter"?` ${pdfNumber(stroke.miterLimit??4)} M`:""}\n[`,c))return;this.part=0;this.to("dash");return true;}
   case "dash":{const stroke=this.paint().stroke!;if(this.part<(stroke.dash?.length??0)){if(!this.emit(`${pdfNumber(stroke.dash!.at(this.part)!)} `,c))return;this.part++;return true;}let sum=0;for(let at=0;at<(stroke.dash?.length??0);at++)sum+=stroke.dash!.at(at)!;const period=2*sum,offset=period>0?(((stroke.dashOffset??0)%period)+period)%period:0;if(!this.emit(`] ${pdfNumber(offset)} d\n`,c))return;this.resetPath();this.pathNode=this.at;this.pathMap=null;this.pathBack="pathPaint";this.strokePass=true;this.to("path");return true;}
   case "asset":{const n=this.node();if(n.content.kind!=="image")throw Error("PDF image authority mismatch");if(this.search===this.plan!.assets.length)throw Error("drawing.export.missing-authored-image-identity");if(this.plan!.assets.at(this.search)!.id!==n.content.asset){this.search++;return true;}const{width,height,crop}=n.content,asset=this.plan!.assets.at(this.search)!,source=asset.picture??asset.image,file=passed(asset,this.luma),sx=crop?width/crop[2]:1,sy=crop?height/crop[3]:1,key=this.search*2+(this.luma?1:0),shared=this.images.get(key);if(shared===undefined&&this.bytes+(file?.page.length??asset.image.width*asset.image.height*4)>this.limits.maxOutputBytes)throw Error(IMAGE_LIMIT);let object=shared;if(object===undefined){object=this.claim(0);if(!file)this.claim(1);}const draw=crop?`q 0 0 ${pdfNumber(width)} ${pdfNumber(height)} re W n ${pdfNumber(source.width*sx)} 0 0 ${pdfNumber(-source.height*sy)} ${pdfNumber(-crop[0]*sx)} ${pdfNumber((source.height-crop[1])*sy)} cm ${upright(file)}/X${object} Do Q\n`:`q ${pdfNumber(width)} 0 0 ${pdfNumber(-height)} 0 ${pdfNumber(height)} cm ${upright(file)}/X${object} Do Q\n`;if(!this.emit(draw,c))return;if(shared===undefined){this.images.set(key,object);this.picture={image:asset.image,object,after:"next",luma:this.luma,file};}this.to("leafEnd");return true;}
   case "leafEnd":if(!this.emit("Q\n",c))return;this.to(this.picture?.after==="next"?"imageRgb":"next");return true;
   case "imageRgb":case "imageAlpha":{const picture=this.picture!,image=picture.image,alpha=this.phase==="imageAlpha";if(picture.file){if(!this.stream(picture.object,XOBJECT,fileDictionary(picture.file),c))return;this.sourceAt=0;this.#pageCursor=picture.file.page.cursor();this.functionAlpha=false;this.to("imageData");return true;}if(!this.stream(picture.object+(alpha?1:0),alpha?PRIVATE:XOBJECT,`/Type /XObject /Subtype /Image /Width ${image.width} /Height ${image.height} /ColorSpace /Device${alpha?"Gray":"RGB"} /BitsPerComponent 8${alpha?"":` /SMask ${picture.object+1} 0 R`}`,c))return;this.sourceAt=0;this.functionAlpha=alpha;this.to("imageData");return true;}
   case "imageData":{const picture=this.picture!,image=picture.image,total=picture.file?picture.file.page.length:image.width*image.height*(this.functionAlpha?1:3);if(picture.file&&this.sourceAt<total){if(!c.work.copyBytes(32))return;const step=this.#pageCursor!.peek(4096);if(step.bytes.length&&!this.emit(step.bytes,c))return;step.commit();this.#pageCursor!.advanceSpan();this.sourceAt+=step.bytes.length;return true;}if(this.sourceAt<total){if(this.bytes===this.limits.maxOutputBytes)throw Error("PDF private body byte limit exceeded");const target=this.target(),before=target.byteLength,index=this.sourceAt,pixel=this.functionAlpha?index:Math.floor(index/3),value=this.functionAlpha?image.pixels[pixel*4+3]!:picture.luma?Math.round(luminance(image.pixels[pixel*4]!,image.pixels[pixel*4+1]!,image.pixels[pixel*4+2]!)):image.pixels[pixel*4+index%3]!;if(!target.write(value,c.work,c.retainedTurn))return;this.sourceAt++;this.account(before);c.postSemanticWork();return;}if(!this.functionAlpha&&!picture.file){this.to("imageAlpha");return true;}if(picture.after==="next"){this.to("next");return true;}this.picture=null;if(picture.after==="paint"){this.to("paintState");return true;}this.at=this.filtered!.at;this.filtered=null;this.to("node");return true;}
   case "next":this.at++;this.part=0;this.search=0;this.to("node");return true;
   default:throw Error("PDF writer stage invalid");
  }
  return true;
 }
 /** 📄️ Writes the page tree, the shared resource dictionary, the file body and the xref table. */
 private fileStep(c:RetainedWorkProducerStep):boolean|void{
  const[,,width,height]=this.limits.viewBox;
  switch(this.phase){
   case "catalog":if(!this.create(1,PRIVATE,c))return;if(!this.emit("<< /Type /Catalog /Pages 2 0 R >>",c))return;this.to("pages");return true;
   case "pages":if(!this.create(2,PRIVATE,c))return;if(!this.emit("<< /Type /Pages /Count 1 /Kids [3 0 R] >>",c))return;this.to("page");return true;
   case "page":if(!this.create(3,PRIVATE,c))return;if(!this.emit(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${pdfNumber(width)} ${pdfNumber(height)}] /Group << /S /Transparency /CS /DeviceRGB >> /Resources 5 0 R /Contents 6 0 R >>`,c))return;this.to("resources");return true;
   case "resources":if(!this.create(RESOURCES,PRIVATE,c))return;if(!this.emit("<< /XObject << ",c))return;this.object=DEFAULT_STATE;this.resourcePart=XOBJECT;this.to("resourceEntries");return true;
   case "resourceEntries":{if(this.object<this.#store.length){const body=this.#store.object(this.object);if(body&&body.category===this.resourcePart){if(!this.emit(`/${["","X","G","S","P"][this.resourcePart]}${this.object} ${this.object} 0 R `,c))return;}this.object++;return true;}if(!this.emit(["",">> /ExtGState << ",">> /Shading << ",">> /Pattern << ",">> >>"][this.resourcePart]!,c))return;this.object=DEFAULT_STATE;if(this.resourcePart===PATTERN)this.to("fileHeader");else this.resourcePart++;return true;}
   case "fileHeader":if(!this.emit("%PDF-1.4\n%\u00e2\u00e3\u00cf\u00d3\n",c,0))return;this.object=1;this.phase="objectHeader";break;
   case "objectHeader":if(this.object===this.#store.length){this.object=this.#store.length-1;this.phase="freeChain";break;}if(!this.#store.object(this.object)){this.object++;break;}if(!this.#offsetReady){if(!this.#store.setOffset(this.object,this.#output.byteLength,c))return;this.#offsetReady=true;return;}{const value=this.#store.object(this.object)!;if(!this.emit(`${this.object} 0 obj\n${value.stream?`<< ${value.dict.at(0)!} /Length ${value.length} >>\nstream\n`:""}`,c,0))return;}this.#offsetReady=false;this.objectPage=0;this.phase="objectData";break;
   case "objectData":{const value=this.#store.object(this.object)!;if(this.objectPage<value.pages.length){const index=this.objectPage,page=value.pages.at(index)!;if(!this.emit(index===value.pages.length-1?page.subarray(0,value.used===PAGE?PAGE:value.used):page,c,0))return;this.objectPage++;return;}if(!this.emit(`${value.stream?"\nendstream\n":"\n"}endobj\n`,c,0))return;this.object++;this.phase="objectHeader";break;}
   case "freeChain":if(this.object>0){if(!this.#store.object(this.object)){if(!this.#store.setOffset(this.object,this.nextFree,c))return;this.nextFree=this.object;}this.object--;break;}this.xref=this.#output.byteLength;if(!this.emit(`xref\n0 ${this.#store.length}\n${String(this.nextFree).padStart(10,"0")} 65535 f \n`,c,0))return;this.object=1;this.phase="xref";break;
   case "xref":if(this.object<this.#store.length){const index=this.object,offset=this.#store.offset(index),row=`${String(offset).padStart(10,"0")} ${this.#store.object(index)?"00000 n":"00000 f"} \n`;if(!this.#output.write(row.charCodeAt(this.part),c.work,c.retainedTurn))return;if(++this.part===row.length){this.part=0;this.object++;}c.postSemanticWork();return;}if(!this.emit(`trailer\n<< /Size ${this.#store.length} /Root 1 0 R >>\nstartxref\n${this.xref}\n%%EOF\n`,c,0))return;this.phase="complete";break;
  }
  return true;
 }
 advance(items:number,work:RetainedWorkLedger):PdfWriteProgress{return this.#runtime.advance(items,work,{maximumWork:this.limits.maxWork,workLimitMessage:"drawing.export.pdf-work-limit-exceeded",validate:()=>{if(this.aborted||this.transferred)throw new DOMException("PDF writer cancelled","AbortError");if(this.failure!==null)throw this.failure;},stopped:()=>this.#outputOwner!==null,semanticWork:()=>this.work,recordSemanticWork:n=>{this.work+=n;},settlementPending:()=>this.settlementPending(),failurePending:()=>this.failurePending(),step:c=>{try{this.step(c);}catch(error){this.failure=error;throw error;}finally{this.#demand=c.work.nextDemand;}},progress:()=>this.progress()});}
 result():EncodedBytePages{if(this.aborted||this.transferred||this.failure!==null||this.#outputOwner===null)throw Error("PDF output incomplete or cancelled");return this.#outputOwner;}
 cancel():void{this.aborted=true;}
 intoRetirement():{job:RetainedWorkRetirementCursor;output:EncodedBytePages|null}{if(this.transferred)throw Error("PDF ownership already transferred");const output=!this.aborted&&this.failure===null?this.#outputOwner:null;this.transferred=true;this.aborted=true;const rasters:RetainedWorkRetirementCursor[]=[];if(this.#rasterClose)rasters.push(this.#rasterClose);if(this.#raster)rasters.push(this.#raster.intoRetirement().job);this.#raster=null;this.#rasterClose=null;this.filtered=null;this.picture=null;this.#pageCursor=null;let failed=output===null?this.#outputOwner:null;this.#outputOwner=null;let privateOutput=output===null&&failed===null?this.#output.intoRetirement():null,objects:RetainedWorkRetirementCursor|null=this.#store.intoRetirement(),fragment:RetainedWorkRetirementCursor|null=this.#fragment.intoRetirement();let phase=0;const job=new RetainedWorkRetirement((work,turn)=>{for(;;){const raster=rasters.at(-1);if(raster){if(!raster.terminalIsEmpty()){try{raster.advance(1,work);}finally{turn.commitActualWork(raster.lastTurnWork());}return false;}if(!work.canStep())return false;rasters.pop();turn.commitActualWork();return false;}if(phase===0){if(!work.canStep())return false;this.#pendingBytes=null;phase++;turn.commitActualWork();return false;}const child=phase===1?fragment:phase===2?objects:phase===3?failed:phase===4?privateOutput:null;if(child!==null){if(!child.terminalIsEmpty()){try{child.advance(1,work);}finally{turn.commitActualWork(child.lastTurnWork());}return false;}if(phase===1)fragment=null;else if(phase===2)objects=null;else if(phase===3)failed=null;else privateOutput=null;phase++;if(!work.canStep())return false;turn.commitActualWork();return false;}if(phase<5){phase++;continue;}if(phase===5){if(!this.#arcs.retireOne(work,turn)||turn.actualWork()>0)return false;phase++;continue;}if(phase===6){if(!work.canStep())return false;this.plan=null;phase++;turn.commitActualWork();return false;}return true;}});return{job,output};}
 retireOutput(output:EncodedBytePages):RetainedWorkRetirementCursor{return output;}
}
