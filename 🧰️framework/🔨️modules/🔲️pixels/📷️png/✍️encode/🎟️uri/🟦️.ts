/** 🎟️ The PNG data URI is the funded base64 work of the base64 module over the exact completed PNG owner. */
import {RetainedWorkLedger,type RetainedWorkRetirementCursor} from "../../../../🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import type {PngEncodedBytes} from "../🟦️.ts";
import {Base64EncodeWork,Base64EncodedBytes} from "../../../../🚪️io/🔤️base64/🟦️.ts";
export {Base64EncodeWork,Base64EncodedBytes};

/** 🖼️ Holds the exact completed PNG owner until its data URI work and funded source retirement finish. */
export class PngUriWork {
 #png:PngEncodedBytes|null;#encoder:Base64EncodeWork|null;
 constructor(png:PngEncodedBytes,maximumBytes:number){this.#encoder=new Base64EncodeWork(png.bytes,maximumBytes,"data:image/png;base64,");this.#png=png;}
 lastTurnWork():number{return this.#encoder?.lastTurnWork()??0;}
 advance(items:number,work:RetainedWorkLedger):{done:boolean;work:number}{if(!this.#encoder)throw Error("PNG URI ownership transferred");return this.#encoder.advance(items,work);}
 result():Base64EncodedBytes{if(!this.#encoder)throw Error("PNG URI ownership transferred");return this.#encoder.result();}
 cancel():void{if(!this.#encoder)throw Error("PNG URI ownership transferred");this.#encoder.cancel();}
 intoRetirement():{job:RetainedWorkRetirementCursor;output:Base64EncodedBytes|null}{
  if(!this.#encoder||!this.#png)throw Error("PNG URI ownership transferred");const moved=this.#encoder.intoRetirement();let child:RetainedWorkRetirementCursor|null=moved.job,png:PngEncodedBytes|null=this.#png,last=0,total=0;this.#encoder=null;this.#png=null;
  const job:RetainedWorkRetirementCursor=Object.freeze({nextDemand:()=>child?child.nextDemand():png?png.nextDemand():{copyBytes:0,capacityBytes:0,releaseBytes:0,depth:0},lastTurnWork:()=>last,terminalIsEmpty:()=>child===null&&png===null,advance:(items:number,work:RetainedWorkLedger)=>{last=0;if(child){child.advance(items,work);last=child.lastTurnWork();total+=last;if(child.terminalIsEmpty())child=null;}else if(png){png.advance(items,work);last=png.lastTurnWork();total+=last;if(png.terminalIsEmpty())png=null;}return{done:child===null&&png===null,work:total};}});return{job,output:moved.output};
 }
}