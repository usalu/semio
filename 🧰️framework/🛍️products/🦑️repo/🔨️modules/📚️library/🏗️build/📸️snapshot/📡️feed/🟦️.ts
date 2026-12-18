import {existsSync} from "node:fs";
import {connect} from "node:net";
import {join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};

/** 📡️ How the change feed of the live checkout is asked: the kind, the socket of its daemon below the checkout, the time and the bytes one answer may take. */
export type SnapshotFeedPolicyV1=Readonly<{kind:"git-fsmonitor"|"off";socket:string;timeoutMilliseconds:number;maximumBytes:number}>;
/** 🔔️ One answer of the feed: the token that names the moment of the question and the paths that changed since the token that was asked (a trailing `/` names a directory whose entries changed); no paths means everything may have changed (an unknown token, a restarted daemon). */
export type SnapshotFeedAnswerV1=Readonly<{token:string;paths?:readonly string[]}>;
/** 🔌️ The seam of one question: the request bytes sent to the socket, the bytes answered; nothing when the daemon is absent, too slow or too talkative. */
export type SnapshotFeedConnectV1=(socket:string,request:Buffer,limits:SnapshotFeedPolicyV1,signal?:AbortSignal)=>Promise<Buffer|undefined>;
/** 🛰️ The question a caller asks: the checkout, the token of its last answer (empty for the first one). */
export type SnapshotFeedAskV1=(root:string,token:string,signal?:AbortSignal)=>Promise<SnapshotFeedAnswerV1|undefined>;

const rules=policy.feed as SnapshotFeedPolicyV1,socketMaximum=103;

/** 📦️ Frames one text as the packet line the daemon reads: four hexadecimal digits of the length, the text, then the flush `0000`.
 * @see https://git-scm.com/docs/protocol-common#_pkt_line_format */
export const snapshotFeedRequestV1=(token:string):Buffer=>{
 const body=Buffer.from(token,"utf8");
 return Buffer.concat([Buffer.from((body.length+4).toString(16).padStart(4,"0"),"latin1"),body,Buffer.from("0000","latin1")]);
};

/** 🧩️ Reads one answer: packet lines up to the flush, whose joined text is `<token>\0` followed by `<path>\0` for every changed path (the single path `/` means everything). Nothing when the framing is torn or the flush is missing, so a truncated answer is never taken for a quiet tree. */
export function snapshotFeedDecodeV1(bytes:Uint8Array):SnapshotFeedAnswerV1|undefined{
 const buffer=Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength),parts:Buffer[]=[];
 let at=0,flushed=false;
 while(at+4<=buffer.length){
  const head=buffer.toString("latin1",at,at+4);
  if(!/^[0-9a-f]{4}$/u.test(head))return undefined;
  const length=parseInt(head,16);
  if(length===0){at+=4;flushed=true;break;}
  if(length<4||at+length>buffer.length)return undefined;
  parts.push(buffer.subarray(at+4,at+length));at+=length;
 }
 if(!flushed||at!==buffer.length||parts.length===0)return undefined;
 const fields=Buffer.concat(parts).toString("utf8").split("\0");
 if(fields.pop()!==""||fields.length===0||fields[0]===""||fields.some(field=>field.includes("\n")))return undefined;
 const [token,...paths]=fields as [string,...string[]];
 return paths.length===1&&paths[0]==="/"?{token}:{token,paths};
}

const connectV1:SnapshotFeedConnectV1=(socket,request,limits,signal)=>new Promise(done=>{
 if(Buffer.byteLength(socket)>socketMaximum||signal?.aborted||!existsSync(socket))return done(undefined);
 const chunks:Buffer[]=[],connection=connect({path:socket});
 let size=0,settled=false;
 const finish=(value:Buffer|undefined):void=>{
  if(settled)return;
  settled=true;clearTimeout(timer);signal?.removeEventListener("abort",abort);connection.destroy();done(value);
 },abort=():void=>finish(undefined),timer=setTimeout(abort,limits.timeoutMilliseconds);
 signal?.addEventListener("abort",abort,{once:true});
 connection.on("connect",()=>connection.write(request));
 connection.on("data",chunk=>{size+=chunk.length;if(size>limits.maximumBytes)finish(undefined);else chunks.push(chunk);});
 connection.on("end",()=>finish(Buffer.concat(chunks)));
 connection.on("error",abort);
});

/** 🛰️ Asks the change feed of a checkout what changed since `token`: the daemon first settles a cookie in the checkout, so every write that finished before the question is in the answer (the barrier that makes the answer a witness). Nothing when the feed is off, the daemon is not running or its answer is unusable; the caller then scans the closure.
 * @see https://git-scm.com/docs/git-fsmonitor--daemon */
export async function snapshotFeedAskV1(root:string,token:string,signal?:AbortSignal,limits:SnapshotFeedPolicyV1=rules,connection:SnapshotFeedConnectV1=connectV1):Promise<SnapshotFeedAnswerV1|undefined>{
 if(limits.kind==="off"||token.includes("\0")||Buffer.byteLength(token)>4096)return undefined;
 const bytes=await connection(join(root,limits.socket),snapshotFeedRequestV1(token),limits,signal);
 return bytes===undefined?undefined:snapshotFeedDecodeV1(bytes);
}
