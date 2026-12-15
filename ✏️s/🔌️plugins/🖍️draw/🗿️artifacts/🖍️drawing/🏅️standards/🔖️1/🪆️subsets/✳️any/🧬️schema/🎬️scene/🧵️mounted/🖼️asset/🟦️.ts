/** 🖼️ A prepared raster and its browser source stay paired through bounded encoding and retirement. */
import {PngEncodeJob,PngUriWork,type PngEncodedBytes,type Base64EncodedBytes} from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🟦️.ts";
import type {RetainedWorkLedger,RetainedWorkDemand,RetainedWorkRetirementCursor} from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import type {RasterSceneAsset} from "../../📷️raster/🟦️.ts";

/** 🔗️ The original scene asset remains the authority for the completed encoded source. */
export type PreparedRasterSource={readonly asset:RasterSceneAsset;readonly uri:Base64EncodedBytes};
const none=():RetainedWorkDemand=>({copyBytes:0,capacityBytes:0,releaseBytes:0,depth:0});

/** 🧵️ The scene retains the asset while this job borrows it and its private children retain their outputs. */
export class PreparedRasterSourceWork{
 #png:PngEncodeJob|null;#uri:PngUriWork|null=null;#pending:PngEncodedBytes|null=null;#pngClose:RetainedWorkRetirementCursor|null=null;#result:PreparedRasterSource|null=null;#cancelled=false;#transferred=false;#failure:unknown=null;#work=0;
 readonly asset:RasterSceneAsset;private readonly maximumUriBytes:number;
 constructor(asset:RasterSceneAsset,maximumPngBytes:number,maximumUriBytes:number){this.asset=asset;this.maximumUriBytes=maximumUriBytes;this.#png=new PngEncodeJob(asset.image,maximumPngBytes);}
 advance(items:number,ledger:RetainedWorkLedger):{done:boolean;work:number}{
  if(this.#cancelled||this.#transferred)throw Error("prepared raster source inactive");if(this.#failure)throw this.#failure;if(this.#result)return{done:true,work:this.#work};
  if(this.#png){const progress=this.#png.advance(items,ledger);this.#work+=this.#png.lastTurnWork();if(progress.done){const moved=this.#png.intoRetirement();this.#png=null;this.#pngClose=moved.job;if(!moved.output)throw Error("completed PNG owner missing");this.#pending=moved.output;try{this.#uri=new PngUriWork(this.#pending,this.maximumUriBytes);this.#pending=null;}catch(error){this.#failure=error;throw error;}}return{done:false,work:this.#work};}
  const uri=this.#uri!;const progress=uri.advance(items,ledger);this.#work+=uri.lastTurnWork();if(progress.done)this.#result=Object.freeze({asset:this.asset,uri:uri.result()});return{done:!!this.#result,work:this.#work};
 }
 result():PreparedRasterSource{if(this.#cancelled||this.#transferred||this.#failure||!this.#result)throw Error("prepared raster source incomplete");return this.#result;}
 cancel():void{this.#cancelled=true;}
 intoRetirement():{job:RetainedWorkRetirementCursor;output:PreparedRasterSource|null}{
  if(this.#transferred)throw Error("prepared raster source already transferred");this.#transferred=true;const output=this.#cancelled||this.#failure?null:this.#result;
  if(this.#png){this.#png.cancel();const moved=this.#png.intoRetirement();this.#pngClose=moved.job;this.#png=null;}
  let uriClose:RetainedWorkRetirementCursor|null=null,discard:RetainedWorkRetirementCursor|null=this.#pending;this.#pending=null;if(this.#uri){if(!output)this.#uri.cancel();const moved=this.#uri.intoRetirement();uriClose=moved.job;discard=output?null:moved.output;this.#uri=null;}
  let pngClose=this.#pngClose,last=0,total=0;this.#pngClose=null;this.#result=null;this.#cancelled=true;
  const job:RetainedWorkRetirementCursor=Object.freeze({nextDemand:()=>uriClose?uriClose.nextDemand():discard?discard.nextDemand():pngClose?pngClose.nextDemand():none(),lastTurnWork:()=>last,terminalIsEmpty:()=>!uriClose&&!discard&&!pngClose,advance:(items:number,ledger:RetainedWorkLedger)=>{last=0;const child=uriClose??discard??pngClose;if(child){child.advance(items,ledger);last=child.lastTurnWork();total+=last;if(child.terminalIsEmpty()){if(child===uriClose)uriClose=null;else if(child===discard)discard=null;else pngClose=null;}}return{done:!uriClose&&!discard&&!pngClose,work:total};}});return{job,output};
 }
}
