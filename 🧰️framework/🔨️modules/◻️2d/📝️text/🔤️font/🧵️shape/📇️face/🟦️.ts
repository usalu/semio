import {RetainedWorkProducerRuntime,type RetainedWorkProducerStep} from "../../../../../🌱️value/📋️list/🔗️persistent/🎟️work/📈️producer/🟦️.ts";
import {FontGlyphSequence,retireFontGlyphSequence} from "../🧩️context/🪄️apply/🏪️workspace/🟦️.ts";
import {RetainedWorkLedger,RetainedWorkBuffer,type RetainedWorkInputSequence} from "../../../../../🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
/** 📇️ One original font source covers an entire admitted Unicode grapheme before layout begins; a grapheme no source covers is one `.notdef` glyph of the first source. */
import {type FontFace,type FontOutlineLimits,type FontProgress} from "../../🟦️.ts";
import {type UnicodeData} from "../🌐️unicode/🟦️.ts";
import type {NormalizedScalar} from "../🌐️unicode/🧵️normalize/🟦️.ts";
import type {UnicodeCluster} from "../🌐️unicode/🧵️cluster/🟦️.ts";
import {FontCanonicalScalarJob,type FontMappedScalar} from "./🧵️scalar/🟦️.ts";
import {RetainedWorkRetirement,type RetainedWorkRetirementCursor,retireRetainedWorkBuffer,retireRetainedWorkBuffers,retireRetainedWorkArchive,retireRetainedWorkChildren,retainedWorkChildRetirement,retireRetainedWorkMatcher} from "../../../../../🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
export type {FontMappedScalar};
export type FontClusterMapping={face:number;glyphs:FontGlyphSequence};
export class FontClusterFaceJob{
 private producer=new RetainedWorkProducerRuntime();
 private phase="font";private faceAt:number;private mapAt=0;private work=0;private aborted=false;private transferred=false;private notdef=false;private failure:unknown=null;private scalarJob:FontCanonicalScalarJob|null=null;private scalarOutput:RetainedWorkBuffer<FontMappedScalar>|null=null;private copyAt=0;private scalarOutputs=new RetainedWorkBuffer<RetainedWorkBuffer<FontMappedScalar>>(8);private children=new RetainedWorkBuffer<RetainedWorkRetirementCursor>(8);private output:FontClusterMapping;private failed=new RetainedWorkBuffer<FontGlyphSequence>(8);
 private data:UnicodeData;private faces:RetainedWorkInputSequence<FontFace>;private source:RetainedWorkInputSequence<NormalizedScalar>;private cluster:UnicodeCluster;private limits:FontOutlineLimits;
 constructor(data:UnicodeData,faces:RetainedWorkInputSequence<FontFace>,source:RetainedWorkInputSequence<NormalizedScalar>,cluster:UnicodeCluster,startFace:number,limits:FontOutlineLimits){this.data=data;this.faces=faces;this.source=source;this.cluster=cluster;this.limits=limits;this.faceAt=startFace;this.output={face:startFace,glyphs:new FontGlyphSequence()};if(faces.length===0||faces.length>32||!Number.isInteger(startFace)||startFace<0||startFace>=faces.length||!Number.isInteger(cluster.start)||!Number.isInteger(cluster.end)||cluster.start<0||cluster.end>source.length||cluster.start>=cluster.end||cluster.end-cluster.start>limits.maxGlyphs)this.failure=Error("Invalid original font cluster authority");}
 private mapped():number{return this.notdef?1:this.cluster.end-this.cluster.start;}
 private step(context:RetainedWorkProducerStep):void{const work=context.work;if(!work.canStep())return;switch(this.phase){
 case "font":context.commitSemanticWork();if(this.faceAt===this.faces.length){this.faceAt=0;this.notdef=true;}this.output.face=this.faceAt;this.mapAt=0;this.phase="scalar";return;
 case "scalar":if(this.mapAt===this.mapped()){this.phase="complete";context.commitControlWork();return;}this.scalarJob=new FontCanonicalScalarJob(this.faces.at(this.faceAt)!,this.data,this.source.at(this.cluster.start+this.mapAt)!,this.limits.maxWork,this.notdef);this.phase="cmap";context.commitControlWork();return;
 case "cmap":if(context.advanceChild(this.scalarJob!).done)this.phase="archiveScalar";return;
 case "archiveScalar":if(!context.slot(this.children))return;{const moved=this.scalarJob!.intoRetirement();context.push(this.children,moved.job);this.scalarJob=null;if(!moved.output){this.phase="rejectFace";return;}this.scalarOutput=moved.output;this.copyAt=0;this.phase="copy";}return;
 case "rejectFace":if(!context.slot(this.failed))return;context.push(this.failed,this.output.glyphs);this.output.glyphs=new FontGlyphSequence();this.faceAt++;this.phase="font";return;
 case "copy":if(this.copyAt===this.scalarOutput!.length){if(!context.slot(this.scalarOutputs))return;context.push(this.scalarOutputs,this.scalarOutput!);this.scalarOutput=null;this.mapAt++;this.phase="scalar";return;}if(!this.output.glyphs.prepareAppend(work,context.retainedTurn))return;if(this.output.glyphs.length===this.limits.maxGlyphs)throw Error("Font cluster glyph limit exceeded");this.output.glyphs.append(work,this.scalarOutput!.get(this.copyAt)!,context.retainedTurn);this.copyAt++;return;
 default:throw Error("Original font cluster stage invalid");}}
 settlementPending():boolean{return this.phase==="archiveScalar"||this.phase==="rejectFace"||this.phase==="copy"||this.phase==="complete"||this.phase==="scalar"&&this.mapAt===this.mapped()||this.phase==="cmap"&&this.scalarJob!.settlementPending();}
 failurePending():boolean{return this.failure!==null||this.scalarJob?.failurePending()===true;}
 lastTurnWork():number{return this.producer.lastTurnWork();}
 lastTurnSemanticWork():number{return this.producer.lastTurnSemanticWork();}
 advance(grant:number,work:RetainedWorkLedger):FontProgress{try{return this.producer.advance(grant,work,{validate:()=>{if(this.aborted||this.transferred)throw Error("Original font cluster cancelled");if(this.failure)throw this.failure;},stopped:()=>this.phase==="complete",settlementPending:()=>this.settlementPending(),failurePending:()=>this.failurePending(),semanticWork:()=>this.work,maximumWork:this.limits.maxWork,workLimitMessage:"Font cluster work limit exceeded",recordSemanticWork:units=>{this.work+=units;},step:context=>this.step(context),progress:()=>({phase:this.phase,work:this.work,done:this.phase==="complete"})});}catch(error){this.failure=error;throw error;}}

 result():FontClusterMapping{if(this.phase!=="complete"||this.aborted||this.transferred||this.failure)throw Error("Original font cluster incomplete");return this.output;}
 cancel():void{this.aborted=true;}
 intoRetirement():{job:RetainedWorkRetirementCursor;output:FontClusterMapping|null}{if(this.transferred)throw Error("Original font cluster ownership transferred");const output=this.phase==="complete"&&!this.aborted&&!this.failure?this.output:null;this.transferred=true;this.aborted=true;const scalar=retainedWorkChildRetirement(this.scalarJob,(value,work,turn)=>retireRetainedWorkBuffer(value,work,turn));return{output,job:new RetainedWorkRetirement((work,turn)=>{if(!scalar(work,turn)||!retireRetainedWorkChildren(this.children,work,turn))return false;if(!retireRetainedWorkArchive(this.scalarOutputs,work,turn,(value,work,turn)=>retireRetainedWorkBuffer(value,work,turn))||!retireRetainedWorkArchive(this.failed,work,turn,(value,work,turn)=>retireFontGlyphSequence(value,work,turn)))return false;if(this.scalarOutput&&!retireRetainedWorkBuffer(this.scalarOutput,work,turn)||!output&&!retireFontGlyphSequence(this.output.glyphs,work,turn))return false;this.source=[];turn.commitActualWork();this.faces=[];this.data={bytes:new Uint8Array(0),layout:this.data.layout};this.failure=null;return true;})};}
}
