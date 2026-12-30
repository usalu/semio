import {dlopen,FFIType as T,ptr} from "bun:ffi";
import {openSync,closeSync,readFileSync,writeSync,statSync,chmodSync} from "node:fs";
import {createHash} from "node:crypto";
const S=dlopen("libSystem.B.dylib",{fsetxattr:{args:[T.i32,T.ptr,T.ptr,T.u64,T.u32,T.i32],returns:T.i32},fchflags:{args:[T.i32,T.u32],returns:T.i32}}).symbols;
const C=dlopen("/usr/lib/libcompression.dylib",{compression_encode_buffer:{args:[T.ptr,T.u64,T.ptr,T.u64,T.ptr,T.i32],returns:T.u64},compression_encode_scratch_buffer_size:{args:[T.i32],returns:T.u64}}).symbols;
const K=65536,A=0x801,scratch=new Uint8Array(Number(C.compression_encode_scratch_buffer_size(A))),out=new Uint8Array(K+1024),text=(s:string)=>Buffer.from(s+"\0");
export function write(path:string,data:Uint8Array,mode:number){
 const f=openSync(path,"wx",0o600),r=openSync(path+"/..namedfork/rsrc","w"),n=Math.ceil(data.length/K),table=new Uint32Array(n+1);let at=table.byteLength;table[0]=at;
 writeSync(r,new Uint8Array(table.buffer),0,at,0);
 for(let i=0;i<n;i++){const piece=data.subarray(i*K,Math.min(data.length,(i+1)*K)),z=Number(C.compression_encode_buffer(out,out.length,piece,piece.length,scratch,A));
  let block:Uint8Array;if(z>0&&z<piece.length)block=out.subarray(0,z);else{block=new Uint8Array(piece.length+1);block[0]=0xff;block.set(piece,1);}
  for(let o=0;o<block.length;)o+=writeSync(r,block,o,block.length-o,at+o);at+=block.length;table[i+1]=at;}
 writeSync(r,new Uint8Array(table.buffer),0,table.byteLength,0);closeSync(r);
 const h=Buffer.alloc(16);h.writeUInt32LE(0x636d7066,0);h.writeUInt32LE(12,4);h.writeBigUInt64LE(BigInt(data.length),8);
 if(S.fsetxattr(f,text("com.apple.decmpfs"),h,16n,0x20 as never,0)!==0&&S.fsetxattr(f,text("com.apple.decmpfs"),h,16n,0,0x20)!==0)throw Error("attribute");
 if(S.fchflags(f,0x20)!==0)throw Error("flag");closeSync(f);chmodSync(path,mode);
}
const [,,from,to]=process.argv,d=readFileSync(from!),a=process.cpuUsage(),t=performance.now();write(to!,d,statSync(from!).mode&0o777);
const c=process.cpuUsage(a),s=statSync(to!),sha=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex");
console.log(to!.split("/").pop(),"plain MB",(d.length/1e6).toFixed(1),"disk",(100*s.blocks*512/d.length).toFixed(0)+" %","CPU s",((c.user+c.system)/1e6).toFixed(2),"clock s",((performance.now()-t)/1000).toFixed(2),"flags ok",s.size===d.length,"same",sha(d)===sha(readFileSync(to!)));
