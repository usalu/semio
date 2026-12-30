/** 📥️ Bounded request-body admission before local persistence. */

export class StaticBodyTooLargeV1 extends Error {}

export async function readStaticBodyV1(request:Request,maximum:number):Promise<Uint8Array<ArrayBuffer>>{
 if(!Number.isSafeInteger(maximum)||maximum<0)throw new RangeError("invalid body limit");
 const reader=request.body?.getReader();if(!reader)return new Uint8Array(0);
 let output=new Uint8Array(0),total=0;
 try{
  for(;;){const {done,value}=await reader.read();if(done)break;if(value.byteLength>maximum-total){await reader.cancel().catch(()=>{});throw new StaticBodyTooLargeV1();}const next=total+value.byteLength;if(next>output.length){const grown=new Uint8Array(Math.min(maximum,Math.max(next,output.length*2,1024)));grown.set(output);output=grown;}output.set(value,total);total=next;}
 }finally{reader.releaseLock();}
 return output.length===total?output:output.slice(0,total);
}
