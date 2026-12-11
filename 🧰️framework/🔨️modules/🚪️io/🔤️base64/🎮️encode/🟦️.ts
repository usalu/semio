/** 🔤️ A bounded base64 encoder retains the original byte owner and a private output until transfer. The caller must not mutate the input while it is retained. */
const alphabet="ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
export interface Base64EncodeGrant {readonly workUnits:number;readonly copyBytes:number;readonly capacityBytes:number}
export interface Base64EncodeReceipt {readonly workUnits:number;readonly readBytes:number;readonly copiedBytes:number;readonly allocatedCapacityBytes:number}
export interface Base64EncodeParts {readonly input:Uint8Array;readonly output:Uint8Array|null}
export class Base64EncodeCursor {
 private input:Uint8Array;private output:Uint8Array|null=null;private at=0;private written=0;private a=0;private b=0;private carry=0;private cancelled=false;private transferred=false;private withdrawn=false;
 readonly outputLength:number;private finished=false;
 get complete():boolean{return this.finished&&!this.cancelled;}
 get consumed():number{return this.at;}
 constructor(input:Uint8Array,maximumOutputBytes:number){
  if(!(input instanceof Uint8Array)||!Number.isSafeInteger(maximumOutputBytes)||maximumOutputBytes<0)throw RangeError("invalid base64 encode input");
  const length=Math.ceil(input.length/3)*4;if(!Number.isSafeInteger(length)||length>maximumOutputBytes)throw RangeError("base64 output limit exceeded");
  this.input=input;this.outputLength=length;
 }
 /** 📐️ Bytes of private output backing requested before the first active turn. */
 nextCapacityByteDemand():number{return this.output===null&&!this.cancelled&&!this.transferred?this.outputLength:0;}
 /** ⏭️ Each work unit consumes one source byte; a completed word needs four copy bytes. */
 advance(grant:Base64EncodeGrant):Base64EncodeReceipt{
  if(this.cancelled||this.transferred)throw Error("base64 encode is inactive");
  for(const n of [grant.workUnits,grant.copyBytes,grant.capacityBytes])if(!Number.isSafeInteger(n)||n<0)throw RangeError("invalid base64 encode grant");
  let workUnits=0,copiedBytes=0,allocatedCapacityBytes=0;
  if(this.complete||grant.workUnits===0)return {workUnits,readBytes:0,copiedBytes,allocatedCapacityBytes};
  if(this.output===null){if(grant.capacityBytes<this.outputLength)return {workUnits,readBytes:0,copiedBytes,allocatedCapacityBytes};this.output=new Uint8Array(this.outputLength);allocatedCapacityBytes=this.outputLength;}
  if(this.input.length===0){this.finished=true;return {workUnits:1,readBytes:0,copiedBytes,allocatedCapacityBytes};}
  while(workUnits<grant.workUnits&&this.at<this.input.length){
   const final=this.at+1===this.input.length,emits=this.carry===2||final;if(emits&&grant.copyBytes-copiedBytes<4)break;
   const value=this.input[this.at++]!;workUnits++;
   if(this.carry===0)this.a=value;else if(this.carry===1)this.b=value;
   this.carry++;
   if(emits){const c=this.carry===3?value:0,b=this.carry>=2?this.b:0,n=(this.a<<16)|(b<<8)|c;
    this.output[this.written++]=alphabet.charCodeAt(n>>>18);this.output[this.written++]=alphabet.charCodeAt((n>>>12)&63);this.output[this.written++]=this.carry>1?alphabet.charCodeAt((n>>>6)&63):61;this.output[this.written++]=this.carry>2?alphabet.charCodeAt(n&63):61;copiedBytes+=4;this.carry=0;}
  }
  if(this.at===this.input.length)this.finished=true;
  return {workUnits,readBytes:workUnits,copiedBytes,allocatedCapacityBytes};
 }
 /** 🛑️ Cancellation withholds the partial result until its owner withdraws it for retirement. */
 cancel():void{this.cancelled=true;}
 /** 📤️ Transfers a complete result once; pending and cancelled work publish nothing. */
 takeOutput():Uint8Array|null{if(!this.complete||this.cancelled||this.transferred)return null;this.transferred=true;const output=this.output;this.output=null;return output;}
 /** ♻️ Returns both original and partial backing for caller-controlled retirement. */
 withdraw():Base64EncodeParts{if(this.withdrawn)throw Error("base64 encode already withdrawn");this.withdrawn=true;this.transferred=true;const parts={input:this.input,output:this.output};this.output=null;return parts;}
}