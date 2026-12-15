import {resolve} from "node:path";

/** 📜️ Projects a bounded Cargo JSON stream to the host executable, control records and diagnostic tail. */
export class CargoHostStreamV1 {
 private pending=Buffer.alloc(0);
 private tail=Buffer.alloc(0);
 private selected:string|null=null;
 private dropping=false;
 private truncated=false;
 private readonly part:number;
 private readonly manifest: string;
 private readonly record?: (value:unknown)=>boolean;
 constructor(maximumBytes:number,manifest:string,record?:(value:unknown)=>boolean){ this.manifest=manifest;this.record=record;this.part=Math.max(1,Math.floor(maximumBytes/4));}
 private diagnostic(bytes:Buffer):void{
  const combined=Buffer.concat([this.tail,bytes.subarray(Math.max(0,bytes.length-this.part))]);
  if(combined.length>this.part||bytes.length>this.part)this.truncated=true;
  this.tail=combined.subarray(Math.max(0,combined.length-this.part));
 }
 stderr(bytes:Buffer):void{this.diagnostic(bytes);}
 private line(bytes:Buffer):void{
  const text=bytes.toString("utf8");let value:any;
  try{value=JSON.parse(text);}catch{this.diagnostic(Buffer.from(text+"\n"));return;}
  if(this.record?.(value))return;
  if(value?.reason==="compiler-artifact"&&typeof value.manifest_path==="string"&&resolve(value.manifest_path)===resolve(this.manifest)&&value.target?.name==="host"&&Array.isArray(value.target.kind)&&value.target.kind.includes("bin")&&typeof value.executable==="string"){
   if(Buffer.byteLength(value.executable)<=this.part)this.selected=value.executable;else this.truncated=true;
  }else if(value?.reason==="compiler-message"&&typeof value.message?.rendered==="string")this.diagnostic(Buffer.from(value.message.rendered));
 }
 stdout(bytes:Buffer):void{
  let start=0;
  while(start<bytes.length){
   const end=bytes.indexOf(10,start),stop=end<0?bytes.length:end,fragment=bytes.subarray(start,stop);
   if(!this.dropping){
    if(this.pending.length+fragment.length>this.part){this.pending=Buffer.alloc(0);this.dropping=true;this.truncated=true;}
    else this.pending=Buffer.concat([this.pending,fragment]);
   }
   if(end<0)break;
   if(!this.dropping)this.line(this.pending);
   this.pending=Buffer.alloc(0);this.dropping=false;start=end+1;
  }
 }
 finish():void{if(!this.dropping&&this.pending.length)this.line(this.pending);this.pending=Buffer.alloc(0);}
 executable():string|null{return this.selected;}
 diagnostics():string{return (this.truncated?"[Cargo output truncated; showing diagnostic tail]\n":"")+this.tail.toString("utf8");}
}
