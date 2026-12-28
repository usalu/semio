/** 🧺️ Fonts that arrive at run time: admitted in small steps, shared by content root and released with their last owner. */
import {RetainedWorkProducerRuntime,type RetainedWorkProducerStep} from "../../../../../🌱️value/📋️list/🔗️persistent/🎟️work/📈️producer/🟦️.ts";
import {FontFaceAdmissionJob,type FontFace,type FontOutlineLimits,type FontProgress} from "../../🟦️.ts";
import {RetainedWorkRetirement,type RetainedWorkRetirementCursor,retireRetainedWorkBuffer,retireRetainedWorkChildren,retainedWorkChildRetirement,RetainedWorkBuffer,RetainedWorkLedger} from "../../../../../🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import {admitFont} from "../../🗂️library/🟦️.ts";
import type {FontByteSource} from "../🟦️.ts";

/** 🔢️ Carried faces a host keeps admitted at once, and the bytes they may weigh together. */
export const MAX_CARRIED_FACES=256,MAX_CARRIED_BYTES=256<<20;

/** 🤝️ The admitted faces of carried fonts by content root: one admission serves layout, canvas, outlines and exports. The caller hands in bytes its blob store verified against the root. */
export class CarriedFonts<Faces>{
  private readonly entries=new Map<string,{faces:Faces;bytes:number;owners:Set<string>}>();private held=0;
  private readonly maximumFaces:number;private readonly maximumBytes:number;
  constructor(maximumFaces:number=MAX_CARRIED_FACES,maximumBytes:number=MAX_CARRIED_BYTES){this.maximumFaces=maximumFaces;this.maximumBytes=maximumBytes;}
  /** 🔎️ The admitted faces of `root`, now also held by `owner`; `undefined` when they have to be admitted. */
  claim(root:string,owner:string):Faces|undefined{const entry=this.entries.get(root);entry?.owners.add(owner);return entry?.faces;}
  /** ➕️ Keeps the result of an admission; a full store refuses instead of dropping a font in use. */
  insert(root:string,faces:Faces,bytes:number,owner:string):Faces{
    const known=this.claim(root,owner);
    if(known!==undefined)return known;
    if(this.entries.size>=this.maximumFaces||this.held+bytes>this.maximumBytes)throw Error("font.store-full");
    this.entries.set(root,{faces,bytes,owners:new Set([owner])});this.held+=bytes;
    return faces;
  }
  /** 🚪️ Forgets `owner`; answers the faces no owner needs any more, for the caller to retire. */
  release(owner:string):Faces[]{
    const dropped:Faces[]=[];
    for(const[root,entry]of this.entries)if(entry.owners.delete(owner)&&entry.owners.size===0){this.entries.delete(root);this.held-=entry.bytes;dropped.push(entry.faces);}
    return dropped;
  }
  get size():number{return this.entries.size;}
  get bytes():number{return this.held;}
}

/** ⏳️ Admits a carried face and then the emoji fallback, one record per turn; dropping or cancelling it admits nothing. */
export class CarriedFontAdmissionJob{
 private producer=new RetainedWorkProducerRuntime();private sourceCount=0;private phase:"source"|"child"|"publication"|"faceArchive"|"childArchive"|"complete"="source";private moved:{job:RetainedWorkRetirementCursor;output:FontFace|null}|null=null;
 private child:FontFaceAdmissionJob|null=null;private children=new RetainedWorkBuffer<RetainedWorkRetirementCursor>(16);private faces=new RetainedWorkBuffer<FontFace>(160);private at=0;private work=0;private aborted=false;private transferred=false;private failure:unknown=null;
 private sources:readonly FontByteSource[];private readonly limits:FontOutlineLimits;
 constructor(carried:Uint8Array,fallback:readonly FontByteSource[],limits:FontOutlineLimits){this.sources=[{family:"carried",id:"carried",bytes:carried},...fallback];this.sourceCount=this.sources.length;this.limits=limits;try{admitFont(carried,[],0);}catch(error){this.failure=error;}}
 private step(context:RetainedWorkProducerStep):void{const work=context.work;if(!work.canStep())return;
  if(this.phase==="source"){context.commitSemanticWork();const source=this.sources[this.at]!;this.child=new FontFaceAdmissionJob(source.bytes,this.limits);this.phase="child";return;}
  if(this.phase==="child"){if(context.advanceChild(this.child!).done)this.phase="publication";return;}
  if(this.phase==="publication"){this.moved=this.child!.intoRetirement();this.child=null;this.phase="faceArchive";context.commitControlWork();return;}
  if(this.phase==="faceArchive"){if(!context.slot(this.faces))return;if(!this.moved!.output)throw Error("Completed font catalog child output absent");context.push(this.faces,this.moved!.output);this.phase="childArchive";return;}
  if(this.phase==="childArchive"){if(!context.slot(this.children))return;context.push(this.children,this.moved!.job);this.moved=null;this.at++;this.phase=this.at===this.sourceCount?"complete":"source";return;}
  context.commitSemanticWork();throw Error("Font catalog source phase invalid");
 }
 settlementPending():boolean{return this.phase==="complete"||this.phase==="publication"||this.phase==="faceArchive"||this.phase==="childArchive"||this.phase==="child"&&this.child!==null&&this.child.settlementPending();}
 failurePending():boolean{return this.failure!==null||this.child?.failurePending()===true;}
 lastTurnWork():number{return this.producer.lastTurnWork();}
 lastTurnSemanticWork():number{return this.producer.lastTurnSemanticWork();}
 advance(grant:number,work:RetainedWorkLedger):FontProgress{try{return this.producer.advance(grant,work,{validate:()=>{if(this.aborted||this.transferred)throw Error("Font catalog cancelled");if(this.failure)throw this.failure;},stopped:()=>this.phase==="complete",settlementPending:()=>this.settlementPending(),failurePending:()=>this.failurePending(),semanticWork:()=>this.work,maximumWork:this.limits.maxWork,workLimitMessage:"Font catalog work limit exceeded",recordSemanticWork:units=>{this.work+=units;},step:context=>this.step(context),progress:()=>({phase:this.phase==="complete"?"complete":"admitting",work:this.work,done:this.phase==="complete"})});}catch(error){this.failure=error;throw error;}}
 result():RetainedWorkBuffer<FontFace>{if(this.aborted||this.transferred||this.failure||this.at!==this.sources.length)throw Error("Font catalog incomplete");return this.faces;}
 cancel():void{this.aborted=true;}
 intoRetirement():{job:RetainedWorkRetirementCursor;output:RetainedWorkBuffer<FontFace>|null}{if(this.transferred)throw Error("Font catalog ownership already transferred");const output=!this.aborted&&!this.failure&&this.at===this.sources.length?this.result():null;this.transferred=true;this.aborted=true;const child=retainedWorkChildRetirement(this.child,(value,work,turn)=>true);this.child=null;let staged=this.moved?.job??null;this.moved=null;return{output,job:new RetainedWorkRetirement((work,turn)=>{if(staged){if(!staged.terminalIsEmpty()){const before=turn.actualWork();let complete=false;try{complete=staged.advance(1,work).done;}finally{turn.commitActualWork(staged.lastTurnWork());}if(!complete||turn.actualWork()!==before)return false;}if(!work.canStep())return false;staged=null;turn.commitActualWork();return false;}if(!child(work,turn)||!retireRetainedWorkChildren(this.children,work,turn))return false;if(!output&&!retireRetainedWorkBuffer(this.faces,work,turn))return false;this.sources=[];turn.commitActualWork();return true;})};}
}
