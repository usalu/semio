/** 🎀️ Stroke alignment and arrowheads resolved into filled outline geometry, twin of the Rust scene decoration. */
import {PathFlattenJob} from "@semio-tech/framework/2d/path/flatten";
import {StrokeOutlineJob} from "@semio-tech/framework/2d/path/stroke";
import {BooleanJob} from "@semio-tech/framework/2d/booleans";
import type {PathSegment as KernelPathSegment} from "@semio-tech/framework/2d";
import {RetainedWorkLedger,RetainedWorkRetirement,type RetainedWorkRetirementCursor} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import {RetainedWorkProducerRuntime,type RetainedWorkProducerStep} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/📈️producer/🟦️.ts";
import {ScenePlanBuildJob,ScenePlanOwner,type ScenePlanContent,type ScenePlanNode,type ScenePlanRead} from "../🗺️plan-model/🎟️owned/🟦️.ts";
import {ScenePlanCloseJob} from "../🧹️retire/🟦️.ts";
import {DEFAULT_MITER_LIMIT,type StrokeAlignment,type StrokeArrowhead} from "../../🖊️stroke/🟦️.ts";

type Point=[number,number];
type Contour={points:Point[];closed:boolean};
export type DecoratedStroke={width:number;cap:"butt"|"round"|"square";join:"miter"|"round"|"bevel";dash?:readonly number[]|null;miterLimit?:number;dashOffset?:number;align?:StrokeAlignment;startArrow?:StrokeArrowhead;endArrow?:StrokeArrowhead};
export const DECORATION_TOLERANCE=0.1;
export const CIRCLE_HEAD_SIDES=32;
const ledger=():RetainedWorkLedger=>new RetainedWorkLedger({maximumItems:4096,maximumCopyBytes:2**30,maximumCapacityBytes:2**30,maximumReleaseBytes:2**30,maximumDepth:256});
function* drive(job:{advance(items:number,work:RetainedWorkLedger):{done:boolean}}):Generator<void,void,void>{while(!job.advance(64,ledger()).done)yield;}
type Rows<T>={readonly length:number;at(index:number):T|undefined};
const list=<T,>(rows:Rows<T>):T[]=>Array.from({length:rows.length},(_,at)=>rows.at(at)!);
const points=(rows:Rows<readonly number[]>):Point[]=>list(rows).map(point=>[point[0]!,point[1]!]);

function* flatten(segments:readonly KernelPathSegment[],transform:readonly number[],tolerance:number):Generator<void,Contour[],void>{
 const job=new PathFlattenJob({segments,transform,tolerance});yield*drive(job);
 return list(job.result()).map(contour=>({closed:contour.closed,points:points(contour.points)}));
}
function* outline(contours:Contour[],transform:readonly number[],stroke:DecoratedStroke,width:number,tolerance:number):Generator<void,Point[][],void>{
 if(contours.length===0)return[];
 const job=new StrokeOutlineJob({contours,transform,tolerance,style:{width,cap:stroke.cap,join:stroke.join,miterLimit:stroke.miterLimit??DEFAULT_MITER_LIMIT,dash:list(stroke.dash??[]),dashOffset:stroke.dashOffset??0}});yield*drive(job);
 return list(job.result()).map(points);
}
function* combine(operation:"union"|"difference"|"intersection",operands:{contours:Point[][];fillRule:"nonzero"|"evenodd"}[]):Generator<void,Point[][],void>{
 const magnitude=operands.reduce((most,operand)=>operand.contours.reduce((most,ring)=>ring.reduce((most,point)=>Math.max(most,Math.abs(point[0]),Math.abs(point[1])),most),most),0);
 const job=new BooleanJob({operation,operands,epsilon:Math.max(1e-8,magnitude*Number.EPSILON*32),maxEdges:262144,maxParameters:1048576,maxAtomicEdges:262144,maxSegments:327680,maxWork:1e9});yield*drive(job);
 const rings:Point[][]=[];
 for(const segment of list(job.result())){if(segment.kind==="move")rings.push([[segment.to[0],segment.to[1]]]);else if(segment.kind==="line")rings.at(-1)!.push([segment.to[0],segment.to[1]]);}
 return rings;
}
/** 🏹️ The polygon of one arrowhead at the contour end `tip`, pointing along the unit vector `outward`, sized in stroke widths. */
export function arrowhead(kind:StrokeArrowhead,tip:Point,outward:Point,width:number):Point[]{
 const local:Point[]=kind==="triangle"?[[2,0],[-2,2],[-2,-2]]:kind==="arrow"?[[1.5,0],[-2.5,2],[-2.5,1],[-0.5,0],[-2.5,-1],[-2.5,-2]]:kind==="circle"?Array.from({length:CIRCLE_HEAD_SIDES},(_,at):Point=>[1.5*Math.cos(2*Math.PI*at/CIRCLE_HEAD_SIDES),1.5*Math.sin(2*Math.PI*at/CIRCLE_HEAD_SIDES)]):kind==="square"?[[1.5,1.5],[-1.5,1.5],[-1.5,-1.5],[1.5,-1.5]]:[[0.5,2],[-0.5,2],[-0.5,-2],[0.5,-2]];
 return local.map(([x,y])=>[tip[0]+(x*outward[0]-y*outward[1])*width,tip[1]+(x*outward[1]+y*outward[0])*width]);
}
function end(source:Point[],atStart:boolean):{tip:Point;outward:Point}|null{
 const ordered=atStart?source:[...source].reverse(),tip=ordered[0];if(!tip)return null;
 const other=ordered.find(point=>Math.hypot(point[0]-tip[0],point[1]-tip[1])>1e-9);if(!other)return null;
 const length=Math.hypot(tip[0]-other[0],tip[1]-other[1]);
 return{tip,outward:[(tip[0]-other[0])/length,(tip[1]-other[1])/length]};
}
/** 🧵️ Resolves one stroke in bounded steps, yielding between kernel grants so the owner can report progress or abandon it. */
export function* decorationSteps(segments:readonly KernelPathSegment[],transform:readonly number[],fillRule:"nonzero"|"evenodd",stroke:DecoratedStroke,tolerance=DECORATION_TOLERANCE):Generator<void,Point[][],void>{
 if(stroke.width<=0)return[];
 const flat=yield*flatten(segments,transform,tolerance),closed=flat.filter(contour=>contour.closed),open=flat.filter(contour=>!contour.closed);
 const operands:{contours:Point[][];fillRule:"nonzero"}[]=[],add=(contours:Point[][]):void=>{if(contours.length>0)operands.push({contours,fillRule:"nonzero"});};
 for(const contour of open)for(const[kind,atStart]of[[stroke.startArrow,true],[stroke.endArrow,false]]as const){const found=kind?end(contour.points,atStart):null;if(kind&&found)add([arrowhead(kind,found.tip,found.outward,stroke.width)]);}
 if(stroke.align&&closed.length>0){const band=yield*outline(closed,transform,stroke,stroke.width*2,tolerance);add(yield*combine(stroke.align==="inside"?"intersection":"difference",[{contours:band,fillRule:"nonzero"},{contours:closed.map(contour=>contour.points),fillRule}]));}
 else add(yield*outline(closed,transform,stroke,stroke.width,tolerance));
 add(yield*outline(open,transform,stroke,stroke.width,tolerance));
 return operands.length===0?[]:yield*combine("union",operands);
}
/** 🖊️ The filled rings, under the nonzero rule and in local coordinates, that one stroke paints; alignment applies to closed contours and arrowheads to open ones. */
export function decoratedOutline(segments:readonly KernelPathSegment[],transform:readonly number[],fillRule:"nonzero"|"evenodd",stroke:DecoratedStroke,tolerance=DECORATION_TOLERANCE):Point[][]{
 const steps=decorationSteps(segments,transform,fillRule,stroke,tolerance);
 for(;;){const turn=steps.next();if(turn.done)return turn.value;}
}
type Painted=Extract<ScenePlanContent,{kind:"path"|"glyphs"}>;
function decorated(node:ScenePlanNode):Painted|null{const content=node.content;return(content.kind==="path"||content.kind==="glyphs")&&content.stroke!==null&&Boolean(content.stroke.align||content.stroke.startArrow||content.stroke.endArrow)?content:null;}
/** 🪧️ Whether any node of the plan carries alignment or arrowheads and therefore needs resolving. */
export const needsDecoration=(plan:ScenePlanRead):boolean=>list(plan.nodes).some(node=>decorated(node)!==null);
export type DocumentDecorationProgress={phase:"decorating"|"complete";nodes:number;total:number;work:number;done:boolean};
/** 🪄️ Rebuilds a completed plan so every decorated stroke becomes a second node under the same identity that fills the resolved outline. */
export class DocumentDecorationJob{
 #runtime=new RetainedWorkProducerRuntime();#input:ScenePlanOwner;#view:ScenePlanRead;#builder:ScenePlanBuildJob;#steps:Generator<void,Point[][],void>|null=null;#paint:ScenePlanNode|null=null;#asset=0;#node=0;#sealed=false;#work=0;#failed=false;#cancelled=false;#moved=false;
 private readonly maximumWork:number;
 constructor(input:ScenePlanOwner,maximumWork:number){this.maximumWork=maximumWork;this.#input=ScenePlanOwner.transfer(input);this.#view=this.#input.borrow();this.#builder=new ScenePlanBuildJob(maximumWork);}
 lastTurnWork():number{return this.#runtime.lastTurnWork();}
 lastTurnSemanticWork():number{return this.#runtime.lastTurnSemanticWork();}
 failurePending():boolean{return this.#failed||this.#builder.failurePending();}
 settlementPending():boolean{return this.#builder.resultReady()||this.#builder.settlementPending();}
 progress():DocumentDecorationProgress{const done=this.#builder.resultReady();return{phase:done?"complete":"decorating",nodes:this.#node,total:this.#view.nodes.length,work:this.#work,done};}
 cancel():void{this.#cancelled=true;}
 advance(items:number,work:RetainedWorkLedger):DocumentDecorationProgress{
  return this.#runtime.advance(items,work,{maximumWork:this.maximumWork,workLimitMessage:"Stroke decoration work limit",validate:()=>{if(this.#moved||this.#cancelled)throw new DOMException("Stroke decoration cancelled","AbortError");},stopped:()=>this.#builder.resultReady(),settlementPending:()=>this.settlementPending(),failurePending:()=>this.failurePending(),semanticWork:()=>this.#work,recordSemanticWork:units=>{this.#work+=units;},step:c=>{try{this.#step(c);}catch(error){this.#failed=true;throw error;}},progress:()=>this.progress()});
 }
 #step(c:RetainedWorkProducerStep):void{
  if(!this.#builder.waiting()){c.advanceChild(this.#builder);return;}
  if(this.#steps!==null){
   c.requireSemanticWork();const turn=this.#steps.next();c.commitSemanticWork();
   if(turn.done){this.#steps=null;this.#paint=this.#outlineNode(turn.value);}
   return;
  }
  const{assets,nodes}=this.#view;
  if(this.#paint!==null){this.#builder.appendNode(this.#paint);this.#paint=null;this.#node++;}
  else if(this.#asset<assets.length){const{id,image,picture}=assets.at(this.#asset++)!,pixels=image.pixels;this.#builder.appendAsset({id,picture,width:image.width,height:image.height,samples:{length:image.width*image.height,at:at=>[pixels[at*4]!,pixels[at*4+1]!,pixels[at*4+2]!,pixels[at*4+3]!]}});}
  else if(this.#node<nodes.length){
   const node=nodes.at(this.#node)!,content=decorated(node);
   if(content===null){this.#builder.appendNode(node);this.#node++;}
   else{const stroke=content.stroke!;this.#builder.appendNode({...node,content:{...content,stroke:null}});this.#steps=decorationSteps(list(content.segments),node.transform,content.fillRule,{...stroke,dash:stroke.dash?list(stroke.dash):null});}
  }else if(!this.#sealed){this.#sealed=true;this.#builder.seal();}
  c.commitControlWork();
 }
 #outlineNode(rings:Point[][]):ScenePlanNode{
  const node=this.#view.nodes.at(this.#node)!,stroke=decorated(node)!.stroke!;
  const segments:KernelPathSegment[]=rings.flatMap(ring=>[...ring.map((to,at):KernelPathSegment=>({kind:at===0?"move":"line",to})),{kind:"close"}as KernelPathSegment]);
  return{...node,content:{kind:"path",segments,fillRule:"nonzero",fill:{kind:"solid",color:stroke.color},stroke:null}};
 }
 intoRetirement():{job:RetainedWorkRetirementCursor;output:ScenePlanOwner|null}{
  if(this.#moved)throw Error("Stroke decoration ownership already transferred");this.#moved=true;this.#steps=null;this.#paint=null;
  const built=this.#builder.intoRetirement(),cursors:RetainedWorkRetirementCursor[]=[new ScenePlanCloseJob(this.#input),built.job];
  const job=new RetainedWorkRetirement((work,turn)=>{const cursor=cursors.at(-1);if(!cursor)return true;const before=turn.actualWork();let done=false;try{done=cursor.advance(1,work).done;}finally{turn.commitActualWork(cursor.lastTurnWork());}if(done&&turn.actualWork()===before){cursors.pop();turn.commitActualWork();}return false;});
  return{job,output:built.output};
 }
}
