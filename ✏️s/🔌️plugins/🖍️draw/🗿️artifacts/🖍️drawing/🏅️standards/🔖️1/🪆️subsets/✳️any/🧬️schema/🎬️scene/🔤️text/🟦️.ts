/** 🔤️ Real Catalog and Run output replace only genuine Scene cells under the original caller ledger. */
import {DRAWING_FONT_FAMILIES,parseDrawingFontFamily,drawingFontFace,type DrawingFontFamily} from "../../📝️text/🔤️family/🟦️.ts";
import {ScenePlanOwner,ScenePlanContentReplaceJob,type ScenePlanRead,type ScenePlanContent,type ScenePlanNode} from "../🗺️plan-model/🎟️owned/🟦️.ts";
import {ScenePlanCloseJob} from "../🧹️retire/🟦️.ts";
import {FontCatalogAdmissionJob,type FontByteSource} from "@semio-tech/framework/2d/text/font/catalog";
import {UnicodeDataAdmissionJob,type UnicodeData} from "@semio-tech/framework/2d/text/font/shape/unicode";
import {FontOutlineRunJob,type FontOutlineRun,type FontRunInput} from "@semio-tech/framework/2d/text/font/run";
import type {FontFace,FontOutlineLimits} from "@semio-tech/framework/2d/text/font";
import {FontParagraphJob,type FontParagraph,type ParagraphStyle} from "../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️run/📄️paragraph/🟦️.ts";
import type {FontRunSpan} from "../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️run/🟦️.ts";
import {LineBreakDataAdmissionJob,type LineBreakData} from "../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape/🌐️unicode/↩️line-break/🟦️.ts";
import type {DrawingTextTypography} from "../../📝️text/📐️typography/🟦️.ts";
import {measureTextPathVertex,placeTextPathGlyph,textPathMatrix,textPathPiece,type DrawingTextPathMatrix,type DrawingTextPathVertex} from "../../📝️text/🧵️path/🟦️.ts";
import type {PathSegment} from "@semio-tech/framework/2d";
import {RetainedWorkBuffer,RetainedWorkLedger,RetainedWorkRetirement,retireRetainedWorkBuffer,type RetainedWorkRetirementCursor,type RetainedWorkDemand,type RetainedWorkTurn} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import {RetainedWorkProducerRuntime,type RetainedWorkProducerStep} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📈️producer/🟦️.ts";
export const DOCUMENT_FONT_LIMITS:FontOutlineLimits={maxFontBytes:67108864,maxTables:128,maxGlyphs:65536,maxPoints:1048576,maxContours:65536,maxComponents:262144,maxDepth:32,maxSegments:65536,maxWork:1e9};
/** ↔️ Box width of a text without authored box: wide enough that no line wraps, so alignment anchors at the text origin. */
const UNBOXED_TEXT_WIDTH=536870912;
/** 📄️ Paragraph authority of one authored typography facet. */
function paragraphStyle(typography:DrawingTextTypography,x:number,y:number,size:number):ParagraphStyle{
 const factor=typography.align==="end"?1:typography.align==="center"?0.5:0,width=typography.boxWidth??UNBOXED_TEXT_WIDTH,left=typography.boxWidth===undefined?x-UNBOXED_TEXT_WIDTH*factor:x;
 return{width,origin:[left,y],size,lineHeight:size*(typography.lineHeight??1.2),tracking:typography.letterSpacing??0,alignment:typography.align==="end"?"right":typography.align==="center"?"center":"left"};
}
export type DocumentTextProgress={phase:"nodes"|"fontSources"|"unicode"|"fonts"|"run"|"geometryAdmission"|"geometry"|"publishing"|"complete";nodes:number;work:number;done:boolean};
function drainCursor(cursor:RetainedWorkRetirementCursor,work:RetainedWorkLedger,turn:RetainedWorkTurn):boolean{const before=turn.actualWork();let done=false;try{done=cursor.advance(1,work).done;}finally{turn.commitActualWork(cursor.lastTurnWork());}return done&&turn.actualWork()===before;}
/** 🧵️ Cursor of one text moving onto its referenced path; `matrix` stays unset when the layer is gone and the text stays straight. */
type TextFollow={matrix:DrawingTextPathMatrix|null;source:{length:number;at(index:number):PathSegment|undefined}|null;reference:PathSegment[];polyline:DrawingTextPathVertex[];segment:number;sample:number;pen:[number,number];start:[number,number];glyph:number;within:number;done:boolean};
const moved=([a,b,c,d,x,y]:DrawingTextPathMatrix,[px,py]:readonly[number,number]):[number,number]=>[a*px+c*py+x,b*px+d*py+y];
/** 🔁️ One outline segment under the rigid motion of its glyph. */
function placedSegment(segment:PathSegment,place:(point:readonly[number,number])=>[number,number]):PathSegment{
 switch(segment.kind){
  case"move":case"line":return{kind:segment.kind,to:place(segment.to)};
  case"quad":return{kind:"quad",ctrl:place(segment.ctrl),to:place(segment.to)};
  case"cubic":return{kind:"cubic",ctrl1:place(segment.ctrl1),ctrl2:place(segment.ctrl2),to:place(segment.to)};
  case"arc":{const from=place([0,0]),along=place([1,0]);return{...segment,rotation:segment.rotation+Math.atan2(along[1]-from[1],along[0]-from[0])*180/Math.PI,to:place(segment.to)};}
  case"close":return segment;
 }
}
/** 🧶️ Borrowed bytes remain caller-owned while every produced cell and pending child retains one close owner. */
export class DocumentTextJob{
 #owner:ScenePlanOwner|null;#view:ScenePlanRead|null;#current:ScenePlanNode|null=null;#producer=new RetainedWorkProducerRuntime();#phase="nodes";#at=0;#work=0;#segments=0;#family="Anta";#aborted=false;#transferred=false;#failed=false;#failure:unknown;#pending:RetainedWorkDemand={copyBytes:0,capacityBytes:0,releaseBytes:0,depth:1};
 #face0:RetainedWorkBuffer<FontFace>|null=null;#face1:RetainedWorkBuffer<FontFace>|null=null;#face2:RetainedWorkBuffer<FontFace>|null=null;#face3:RetainedWorkBuffer<FontFace>|null=null;#face4:RetainedWorkBuffer<FontFace>|null=null;#face5:RetainedWorkBuffer<FontFace>|null=null;#faces:RetainedWorkBuffer<FontFace>|null=null;
 #sources:FontByteSource[]|null=null;#unicodeSource:Uint8Array|null=null;#unicode:UnicodeData|null=null;#unicodeAdmission:UnicodeDataAdmissionJob|null=null;#catalog:FontCatalogAdmissionJob|null=null;#run:FontOutlineRunJob|null=null;#replacement:ScenePlanContentReplaceJob|null=null;#runOutput:FontOutlineRun|null=null;#paragraph:FontParagraphJob|null=null;#paragraphOutput:FontParagraph|null=null;#lineSource:Uint8Array|null=null;#lineData:LineBreakData|null=null;#lineAdmission:LineBreakDataAdmissionJob|null=null;#noSpans=new RetainedWorkBuffer<FontRunSpan>(40);#lines=new RetainedWorkBuffer<readonly[number,number]>(16);#closing:RetainedWorkRetirementCursor|null=null;#afterClose="";
 #follow:TextFollow|null=null;#placed:RetainedWorkBuffer<PathSegment>|null=null;
 #inputs=new RetainedWorkBuffer<FontRunInput>(56);#glyphSources=new RetainedWorkBuffer<ScenePlanContent>(80);readonly #limits:FontOutlineLimits;
 constructor(owner:ScenePlanOwner,limits:FontOutlineLimits=DOCUMENT_FONT_LIMITS){
  const view=ScenePlanOwner.prototype.borrow.call(owner);
  if(view.nodes.length>1024||!Number.isSafeInteger(limits.maxWork)||limits.maxWork<1||limits.maxWork>1e9||!Number.isInteger(limits.maxSegments)||limits.maxSegments<1||limits.maxSegments>65536)throw Error("Invalid text scene contract");
  this.#limits=Object.freeze({...limits});this.#owner=ScenePlanOwner.transfer(owner);this.#view=view;
 }
 #active():ScenePlanRead{if(this.#view===null)throw Error("Text source transferred");return this.#view;}
 #cachedFace():RetainedWorkBuffer<FontFace>|null{switch(this.#family){case"Anta":return this.#face0;case"Kelly Slab":return this.#face1;case"Share Tech Mono":return this.#face2;case"Noto Emoji":return this.#face3;case"Libertinus Serif":return this.#face4;default:return this.#face5;}}
 #cacheFace(value:RetainedWorkBuffer<FontFace>):void{switch(this.#family){case"Anta":this.#face0=value;break;case"Kelly Slab":this.#face1=value;break;case"Share Tech Mono":this.#face2=value;break;case"Noto Emoji":this.#face3=value;break;case"Libertinus Serif":this.#face4=value;break;default:this.#face5=value;}this.#faces=value;}
 needsFontSources():boolean{return this.#phase==="fontSources"&&this.#sources===null&&this.#work<this.#limits.maxWork;}
 fontSourceFamily():string{if(!this.needsFontSources())throw Error("No font source request");return this.#family;}
 admitFontSources(sources:FontByteSource[],unicodeBytes:Uint8Array,lineBreakBytes?:Uint8Array):void{this.#lineSource??=lineBreakBytes??null;if(!this.needsFontSources()||this.#aborted||this.#transferred||!Array.isArray(sources)||!(unicodeBytes instanceof Uint8Array))throw Error("Font sources already admitted");if(this.#unicode!==null&&this.#unicode.bytes!==unicodeBytes)throw Error("Original Unicode source identity differs");this.#sources=sources;this.#unicodeSource=unicodeBytes;}
 nextWorkDemand():RetainedWorkDemand{return this.#pending;}
 lastTurnWork():number{return this.#producer.lastTurnWork();}lastTurnSemanticWork():number{return this.#producer.lastTurnSemanticWork();}
 failurePending():boolean{return this.#failed;}
 settlementPending():boolean{
  if(this.#transferred)return false;
  if(this.#closing!==null)return true;
  if(this.#phase==="nodes")return this.#view!==null&&this.#at===this.#view.nodes.length;
  if(this.#phase==="unicode")return this.#unicodeAdmission?.settlementPending()===true;
  if(this.#phase==="fonts")return this.#catalog?.settlementPending()===true;
  if(this.#phase==="run")return this.#run?.settlementPending()===true;
  if(this.#phase==="lines")return this.#lineAdmission?.settlementPending()===true;
  if(this.#phase==="paragraph")return this.#paragraph?.settlementPending()===true;
  if(this.#phase==="geometry")return this.#replacement?.settlementPending()===true;
  return this.#phase==="pathFind"||this.#phase==="pathSample"||this.#phase==="pathPlace"||this.#phase==="linesTake"||this.#phase==="paragraphTake"||this.#phase==="paragraphTransfer"||this.#phase==="lineCopy"||this.#phase==="unicodeTake"||this.#phase==="fontsTake"||this.#phase==="runTransfer"||this.#phase==="geometryAdmission"||this.#phase==="geometryBirth"||this.#phase==="replacementTake"||this.#phase==="publishing"||this.#phase==="outputClose"||this.#phase==="nodeDone"||this.#phase==="complete";
 }
 #publicPhase():DocumentTextProgress["phase"]{const phase=this.#phase==="childClose"?this.#afterClose:this.#phase;if(phase==="unicodeTake")return"unicode";if(phase==="fontsBirth"||phase==="fontsTake")return"fonts";if(phase==="lines"||phase==="linesTake")return"fonts";if(phase==="paragraphBirth"||phase==="paragraph"||phase==="paragraphTake"||phase==="paragraphTransfer")return"run";if(phase==="lineCopy")return"geometryAdmission";if(phase==="runInput"||phase==="runBirth"||phase==="runTake"||phase==="runTransfer")return"run";if(phase==="geometryBirth"||phase==="pathFind"||phase==="pathSample"||phase==="pathPlace")return"geometryAdmission";if(phase==="replacementTake"||phase==="outputClose"||phase==="nodeDone")return"publishing";switch(phase){case"nodes":case"fontSources":case"unicode":case"fonts":case"run":case"geometryAdmission":case"geometry":case"publishing":case"complete":return phase;default:throw Error("Unknown Text public phase");}}
 progress():DocumentTextProgress{return{phase:this.#publicPhase(),nodes:this.#at,work:this.#work,done:this.#phase==="complete"};}
 #stage(cursor:RetainedWorkRetirementCursor,after:string):void{if(this.#closing!==null)throw Error("Text resident child close already occupied");this.#closing=cursor;this.#afterClose=after;this.#phase="childClose";}
 #step(c:RetainedWorkProducerStep):void{
  switch(this.#phase){
   case"childClose":{let done=false;try{done=this.#closing!.advance(1,c.work).done;}finally{c.retainedTurn.commitActualWork(this.#closing!.lastTurnWork());}if(!done||c.hasActualWork())return;this.#closing=null;this.#phase=this.#afterClose;this.#afterClose="";c.commitControlWork();return;}
   case"nodes":{const view=this.#active();if(this.#at===view.nodes.length){this.#phase="complete";c.commitControlWork();return;}const node=view.nodes.at(this.#at);if(node===undefined)throw Error("Original Text node absent");this.#current=node;const content=node.content;c.commitSemanticWork();if(content.kind!=="text"){if(content.kind==="path"||content.kind==="glyphs"){if(this.#segments+content.segments.length>this.#limits.maxSegments)throw Error("Text scene segment limit exceeded");this.#segments+=content.segments.length;}this.#at++;return;}this.#family=drawingFontFace(parseDrawingFontFamily(content.fontFamily),content.typography?.italic===true);this.#faces=this.#cachedFace();this.#phase=this.#faces===null?"fontSources":"runInput";return;}
   case"fontSources":if(this.#sources===null||this.#unicodeSource===null)throw Error("Text resolution requires admitted font sources");c.requireSemanticWork();if(this.#unicode===null){this.#unicodeAdmission=new UnicodeDataAdmissionJob(this.#unicodeSource,this.#limits.maxWork);this.#phase="unicode";}else this.#phase="fontsBirth";c.commitControlWork();return;
   case"unicode":if(c.advanceChild(this.#unicodeAdmission!).done)this.#phase="unicodeTake";return;
   case"unicodeTake":{const moved=this.#unicodeAdmission!.intoRetirement();this.#unicode=moved.output;if(this.#unicode===null)throw Error("Completed Unicode source absent");this.#unicodeAdmission=null;this.#stage(moved.job,"fontsBirth");c.commitControlWork();return;}
   case"fontsBirth":c.requireSemanticWork();this.#catalog=new FontCatalogAdmissionJob(this.#family,this.#sources!,this.#limits);this.#phase="fonts";c.commitControlWork();return;
   case"fonts":if(c.advanceChild(this.#catalog!).done)this.#phase="fontsTake";return;
   case"fontsTake":{const moved=this.#catalog!.intoRetirement();if(moved.output===null)throw Error("Completed catalog output absent");this.#cacheFace(moved.output);this.#catalog=null;this.#sources=null;this.#unicodeSource=null;this.#stage(moved.job,"runInput");c.commitControlWork();return;}
   case"runInput":{if(!c.slot(this.#inputs))return;const content=this.#current!.content;if(content.kind!=="text")throw Error("Captured Text source changed");if(content.typography){if(this.#lineData===null){if(this.#lineSource===null)throw Error("Text layout requires admitted line-break data");c.requireSemanticWork();this.#lineAdmission=new LineBreakDataAdmissionJob(this.#lineSource,this.#limits.maxWork);this.#phase="lines";c.commitControlWork();return;}this.#phase="paragraphBirth";c.commitControlWork();return;}c.push(this.#inputs,{text:content.content,size:content.size,origin:[content.x,content.y],lineHeight:1.2,kerning:true,outlines:true});this.#phase="runBirth";return;}
   case"lines":if(c.advanceChild(this.#lineAdmission!).done)this.#phase="linesTake";return;
   case"linesTake":{const moved=this.#lineAdmission!.intoRetirement();if(moved.output===null)throw Error("Completed line-break source absent");this.#lineData=moved.output;this.#lineAdmission=null;this.#stage(moved.job,"paragraphBirth");c.commitControlWork();return;}
   case"paragraphBirth":{c.requireSemanticWork();const content=this.#current!.content;if(content.kind!=="text"||!content.typography)throw Error("Captured Text source changed");this.#paragraph=new FontParagraphJob(content.content,this.#faces!,paragraphStyle(content.path?{...content.typography,boxWidth:undefined}:content.typography,content.x,content.y,content.size),this.#noSpans,this.#limits,this.#unicode!,this.#lineData!);this.#phase="paragraph";c.commitControlWork();return;}
   case"paragraph":if(c.advanceChild(this.#paragraph!).done)this.#phase="paragraphTake";return;
   case"paragraphTake":{const output=this.#paragraph!.result();c.commitSemanticWork();if(this.#segments+output.segments.length>this.#limits.maxSegments)throw Error("Text scene segment limit exceeded");this.#segments+=output.segments.length;this.#phase="paragraphTransfer";return;}
   case"paragraphTransfer":{const moved=this.#paragraph!.intoRetirement();if(moved.output===null)throw Error("Completed Text paragraph output absent");this.#paragraphOutput=moved.output;this.#paragraph=null;this.#stage(moved.job,"lineCopy");c.commitControlWork();return;}
   case"lineCopy":{const lines=this.#paragraphOutput!.lines,content=this.#current!.content;if(content.kind!=="text")throw Error("Captured Text source changed");if(this.#lines.length===lines.length){this.#phase="geometryAdmission";c.commitControlWork();return;}if(!c.slot(this.#lines))return;const line=lines.get(this.#lines.length)!;c.push(this.#lines,[line.sourceStart,line.sourceStart+content.content.slice(line.sourceStart,line.sourceEnd).replace(/[\t\n\r ]+$/,"").length]);return;}
   case"runBirth":c.requireSemanticWork();this.#run=new FontOutlineRunJob(this.#faces!,this.#inputs.at(0)!,this.#limits,this.#unicode!);this.#phase="run";c.commitControlWork();return;
   case"run":if(c.advanceChild(this.#run!).done)this.#phase="runTake";return;
   case"runTake":{const output=this.#run!.result();c.commitSemanticWork();if(this.#segments+output.segments.length>this.#limits.maxSegments)throw Error("Text scene segment limit exceeded");this.#segments+=output.segments.length;this.#phase="runTransfer";return;}
   case"runTransfer":{const moved=this.#run!.intoRetirement();if(moved.output===null)throw Error("Completed Text Run output absent");this.#runOutput=moved.output;this.#run=null;this.#stage(moved.job,"geometryAdmission");c.commitControlWork();return;}
   case"pathFind":{const view=this.#active(),node=this.#current!,content=node.content;if(content.kind!=="text"||!content.path)throw Error("Captured Text source changed");let matrix:DrawingTextPathMatrix|null=null,source:TextFollow["source"]=null;
    for(let at=0;at<view.nodes.length&&source===null;at++){const target=view.nodes.at(at)!;if(target.id!==content.path.layerId||target.content.kind!=="path"||target.content.segments.length<1||target.content.segments.length>4096)continue;matrix=textPathMatrix(node.transform,target.transform);if(matrix!==null)source=target.content.segments;}
    this.#follow={matrix,source,reference:[],polyline:[],segment:0,sample:0,pen:[0,0],start:[0,0],glyph:0,within:0,done:source===null};this.#placed=source===null?null:new RetainedWorkBuffer<PathSegment>(56);this.#phase=source===null?"geometryAdmission":"pathSample";c.commitControlWork();return;}
   case"pathSample":{const follow=this.#follow!,segment=follow.source!.at(follow.segment);
    if(segment===undefined){this.#phase="pathPlace";c.commitControlWork();return;}
    const{pieces,point,tangent,jump}=textPathPiece(segment,follow.pen,follow.start,follow.sample),[a,b,d,e]=follow.matrix!;follow.polyline.push(measureTextPathVertex(follow.polyline,moved(follow.matrix!,point),jump,[a*tangent[0]+d*tangent[1],b*tangent[0]+e*tangent[1]]));follow.sample++;
    if(follow.sample>=pieces){follow.sample=0;follow.reference.push(segment);follow.pen=segment.kind==="close"?follow.start:[segment.to[0],segment.to[1]];if(segment.kind==="move")follow.start=follow.pen;follow.segment++;}
    c.commitControlWork();return;}
   case"pathPlace":{const follow=this.#follow!,content=this.#current!.content;if(content.kind!=="text"||!content.path)throw Error("Captured Text source changed");const laid=(this.#paragraphOutput??this.#runOutput)!,glyph=laid.glyphs.get(follow.glyph);
    if(glyph===undefined){follow.done=true;this.#phase="geometryAdmission";c.commitControlWork();return;}
    const place=follow.within<glyph.segmentCount?placeTextPathGlyph(follow.polyline,content.path,[content.x,content.y+content.size],glyph.origin[0],glyph.advance):null;
    if(place===null){follow.glyph++;follow.within=0;c.commitControlWork();return;}
    if(!c.slot(this.#placed!))return;c.push(this.#placed!,placedSegment(laid.segments.get(glyph.segmentStart+follow.within)!,place));follow.within++;return;}
   case"geometryAdmission":{const content=this.#current!.content;if(content.kind!=="text")throw Error("Captured Text source changed");if(content.path&&!this.#follow?.done){this.#phase="pathFind";c.commitControlWork();return;}const outline=this.#placed??(this.#paragraphOutput??this.#runOutput)!.segments;
    if(outline.length===0||(outline.length<3&&outline.at(outline.length-1)!.kind!=="close")){
     if(!c.slot(outline))return;const face=this.#faces!.at(0)!,view=new DataView(face.bytes.buffer,face.bytes.byteOffset),metric=(offset:number)=>view.getInt16(face.hhea.offset+offset)*content.size/face.unitsPerEm;
     const typography=content.typography,advance=content.size*(typography?.lineHeight===undefined?1.2:typography.lineHeight),lines=this.#paragraphOutput?this.#paragraphOutput.lines.length:this.#runOutput!.lines;
     const x=content.x+(typography?.boxWidth===undefined||content.path?0:typography.boxWidth*(typography.align==="end"?1:typography.align==="center"?0.5:0)),y=content.y+content.size;
     c.push(outline,outline.length===0?{kind:"move",to:[x,y-metric(4)]}:outline.length===1?{kind:"line",to:[x,y+Math.max(0,lines-1)*advance-metric(6)]}:{kind:"close"});return;
    }
    if(!c.slot(this.#glyphSources))return;c.push(this.#glyphSources,{kind:"glyphs",content:content.content,x:content.x,y:content.y,size:content.size,fontFamily:content.fontFamily,fillRule:content.fillRule,fill:content.fill,stroke:content.stroke,...(content.typography?{typography:content.typography,lines:Array.from({length:this.#lines.length},(_,index)=>this.#lines.get(index)!)}:{}),...(content.path?{path:{...content.path,matrix:this.#follow!.matrix??content.path.matrix,segments:this.#follow!.reference}}:{}),segments:outline});this.#phase="geometryBirth";return;}
   case"geometryBirth":c.requireSemanticWork();this.#replacement=new ScenePlanContentReplaceJob(this.#owner!,this.#at,this.#glyphSources.at(0)!,{maxWork:this.#limits.maxWork});this.#owner=null;this.#phase="geometry";c.commitControlWork();return;
   case"geometry":if(c.advanceChild(this.#replacement!).done)this.#phase="replacementTake";return;
   case"replacementTake":{const moved=this.#replacement!.intoRetirement();if(moved.output===null)throw Error("Completed Text Scene owner absent");this.#owner=moved.output;this.#replacement=null;this.#stage(moved.job,"publishing");c.commitControlWork();return;}
   case"publishing":if(this.#glyphSources.length){c.pop(this.#glyphSources);return;}if(this.#inputs.length){c.pop(this.#inputs);return;}if(this.#lines.length){c.pop(this.#lines);return;}if(this.#placed){const buffer=this.#placed;this.#placed=null;this.#stage(new RetainedWorkRetirement((work,turn)=>retireRetainedWorkBuffer(buffer,work,turn)),"publishing");c.commitControlWork();return;}this.#phase="outputClose";c.commitControlWork();return;
   case"outputClose":{const paragraph=this.#paragraphOutput;if(paragraph){this.#stage(new RetainedWorkRetirement((work,turn)=>retireRetainedWorkBuffer(paragraph.glyphs,work,turn)&&retireRetainedWorkBuffer(paragraph.lines,work,turn)&&retireRetainedWorkBuffer(paragraph.segments,work,turn)),"nodeDone");c.commitControlWork();return;}const output=this.#runOutput!;this.#stage(new RetainedWorkRetirement((work,turn)=>{if(!retireRetainedWorkBuffer(output.glyphs,work,turn))return false;if(!retireRetainedWorkBuffer(output.paragraphLevels,work,turn))return false;if(!retireRetainedWorkBuffer(output.segments,work,turn))return false;return true;}),"nodeDone");c.commitControlWork();return;}
   case"nodeDone":this.#follow=null;this.#runOutput=null;this.#paragraphOutput=null;this.#current=null;this.#at++;this.#phase="nodes";c.commitControlWork();return;
   default:throw Error("Unknown actual Text source phase");
  }
 }
 advance(items:number,work:RetainedWorkLedger):DocumentTextProgress{
  try{return this.#producer.advance(items,work,{maximumWork:this.#limits.maxWork,workLimitMessage:"Text scene work limit exceeded",validate:()=>{if(this.#aborted||this.#transferred)throw Error("Text scene cancelled");if(this.#failed)throw this.#failure;if(this.#phase!=="complete"&&!work.admitsAbsolute(this.#pending))work.requireAbsolute(this.#pending);},stopped:()=>this.#phase==="complete"||this.needsFontSources(),semanticWork:()=>this.#work,recordSemanticWork:units=>{this.#work+=units;},settlementPending:()=>this.settlementPending(),failurePending:()=>this.failurePending(),step:c=>this.#step(c),progress:()=>this.progress()});}
  catch(error){this.#failed=true;this.#failure=error;throw error;}finally{this.#pending=work.nextDemand;}
 }
 result():ScenePlanRead{if(this.#aborted||this.#transferred||this.#failed||this.#phase!=="complete")throw Error("Text scene incomplete");return this.#owner!.borrow();}
 cancel():void{this.#aborted=true;}
 retireOutput(output:ScenePlanOwner):RetainedWorkRetirementCursor{return new ScenePlanCloseJob(output);}
 intoRetirement():{job:RetainedWorkRetirementCursor;output:ScenePlanOwner|null}{
  if(this.#transferred)throw Error("Text scene ownership already transferred");
  this.#transferred=true;
  const output=!this.#aborted&&!this.#failed&&this.#phase==="complete"?this.#owner:null;this.#aborted=true;
  let prior=this.#closing,unicodeClose:RetainedWorkRetirementCursor|null=null,catalogClose:RetainedWorkRetirementCursor|null=null,runClose:RetainedWorkRetirementCursor|null=null,replacementClose:RetainedWorkRetirementCursor|null=null;
  this.#closing=null;
  if(this.#unicodeAdmission){const moved=this.#unicodeAdmission.intoRetirement();unicodeClose=moved.job;if(moved.output!==null)this.#unicode=moved.output;this.#unicodeAdmission=null;}
  if(this.#catalog){const moved=this.#catalog.intoRetirement();catalogClose=moved.job;if(moved.output!==null)this.#cacheFace(moved.output);this.#catalog=null;}
  if(this.#run){const moved=this.#run.intoRetirement();runClose=moved.job;if(moved.output!==null)this.#runOutput=moved.output;this.#run=null;}
  const paragraphClose:RetainedWorkRetirementCursor[]=[];
  if(this.#lineAdmission){paragraphClose.push(this.#lineAdmission.intoRetirement().job);this.#lineAdmission=null;}
  if(this.#paragraph){const moved=this.#paragraph.intoRetirement();paragraphClose.push(moved.job);if(moved.output!==null)this.#paragraphOutput=moved.output;this.#paragraph=null;}
  if(this.#replacement){const moved=this.#replacement.intoRetirement();replacementClose=moved.job;if(moved.output!==null)this.#owner=moved.output;this.#replacement=null;}
  let scene=this.#owner!==null&&this.#owner!==output?new ScenePlanCloseJob(this.#owner):null;this.#owner=null;let cleared=false;
  const job=new RetainedWorkRetirement((work,turn)=>{
   if(prior){if(!drainCursor(prior,work,turn))return false;prior=null;turn.commitActualWork();return false;}
   if(unicodeClose){if(!drainCursor(unicodeClose,work,turn))return false;unicodeClose=null;turn.commitActualWork();return false;}
   if(catalogClose){if(!drainCursor(catalogClose,work,turn))return false;catalogClose=null;turn.commitActualWork();return false;}
   if(runClose){if(!drainCursor(runClose,work,turn))return false;runClose=null;turn.commitActualWork();return false;}
   if(paragraphClose.length){if(!drainCursor(paragraphClose[0]!,work,turn))return false;paragraphClose.shift();turn.commitActualWork();return false;}
   if(this.#paragraphOutput){const value=this.#paragraphOutput;if(!retireRetainedWorkBuffer(value.glyphs,work,turn)||!retireRetainedWorkBuffer(value.lines,work,turn)||!retireRetainedWorkBuffer(value.segments,work,turn))return false;this.#paragraphOutput=null;turn.commitActualWork();return false;}
   if(this.#placed){if(!retireRetainedWorkBuffer(this.#placed,work,turn))return false;this.#placed=null;turn.commitActualWork();return false;}
   if(!retireRetainedWorkBuffer(this.#lines,work,turn)||!retireRetainedWorkBuffer(this.#noSpans,work,turn))return false;
   if(replacementClose){if(!drainCursor(replacementClose,work,turn))return false;replacementClose=null;turn.commitActualWork();return false;}
   if(this.#runOutput){const value=this.#runOutput;if(!retireRetainedWorkBuffer(value.glyphs,work,turn)||!retireRetainedWorkBuffer(value.paragraphLevels,work,turn)||!retireRetainedWorkBuffer(value.segments,work,turn))return false;this.#runOutput=null;turn.commitActualWork();return false;}
   if(!retireRetainedWorkBuffer(this.#glyphSources,work,turn)||!retireRetainedWorkBuffer(this.#inputs,work,turn))return false;
   if(this.#face0){if(!retireRetainedWorkBuffer(this.#face0,work,turn))return false;this.#face0=null;turn.commitActualWork();return false;}
   if(this.#face1){if(!retireRetainedWorkBuffer(this.#face1,work,turn))return false;this.#face1=null;turn.commitActualWork();return false;}
   if(this.#face2){if(!retireRetainedWorkBuffer(this.#face2,work,turn))return false;this.#face2=null;turn.commitActualWork();return false;}
   if(this.#face3){if(!retireRetainedWorkBuffer(this.#face3,work,turn))return false;this.#face3=null;turn.commitActualWork();return false;}
   if(this.#face4){if(!retireRetainedWorkBuffer(this.#face4,work,turn))return false;this.#face4=null;turn.commitActualWork();return false;}
   if(this.#face5){if(!retireRetainedWorkBuffer(this.#face5,work,turn))return false;this.#face5=null;turn.commitActualWork();return false;}
   if(scene){if(!drainCursor(scene,work,turn))return false;scene=null;turn.commitActualWork();return false;}
   if(!cleared){this.#view=null;this.#current=null;this.#follow=null;this.#faces=null;this.#sources=null;this.#unicodeSource=null;this.#unicode=null;this.#lineSource=null;this.#lineData=null;this.#afterClose="";cleared=true;turn.commitActualWork();return false;}
   return true;
  });
  return{job,output};
 }
}
