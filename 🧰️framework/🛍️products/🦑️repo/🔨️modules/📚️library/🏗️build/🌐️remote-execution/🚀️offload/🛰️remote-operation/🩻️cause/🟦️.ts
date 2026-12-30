import {constants} from "node:os";
import {testFileFailuresV1} from "../../../../🔬️test-file/🩻️failures/🟦️.ts";
import {remoteOperationTextV1} from "../📐️policy/🟦️.ts";

/** 🩻️ Why a failed run failed: the first failing test, no test ran, a signal, an exit status the output does not explain, the budget or a cancel. */
export type RemoteCauseKindV1="failing-test"|"no-test-ran"|"signal"|"exit"|"timeout"|"cancelled";

/** 🩻️ The structured cause of a failed run, in both languages.
 * @see ../🧬️schema/🔣️.json `Cause` */
export type RemoteCauseV1=Readonly<{kind:RemoteCauseKindV1;exitCode:number;signal:string|null;test?:Readonly<{name:string;detail:string}>;en:string;de:string}>;

/** 📏️ How much of each stream a worker kept and what it had to drop between the head and the tail. */
export type RemoteCaptureV1=Readonly<{stdoutBytes:number;stderrBytes:number;droppedStdoutBytes:number;droppedStderrBytes:number}>;

/** 🔢️ The exit status a worker reports for an ended child: its own code, else 128 plus the number of the signal that ended it, else 1. Every signal the host names is covered. */
export const remoteExitCodeOfV1=(code:number|null,signal:string|null|undefined):number=>code??(signal?128+((constants.signals as Readonly<Record<string,number>>)[signal]??0):1);

/** 🔔️ The signal a status above 128 names on this host, `null` when it names none. */
export function remoteSignalOfV1(exitCode:number):string|null{
 const number=exitCode-128;
 return exitCode>128&&number<=64?Object.entries(constants.signals).find(([,value])=>value===number)?.[0]??null:null;
}

/** 🧺️ Keeps the first `head` and the last `limit-head` bytes of a stream and counts what lies between, so the end of a long output, where its cause is, is never the part that is lost. Without a drop it holds the stream whole. */
export class RemoteBoundedCaptureV1{
 private readonly limit:number;private readonly head:number;private readonly first:Buffer[]=[];private readonly last:Buffer[]=[];private firstBytes=0;private lastBytes=0;dropped=0;seen=0;
 constructor(limit:number,head:number=Math.floor(limit/2)){this.limit=limit;this.head=head;}
 push(chunk:Buffer):void{
  this.seen+=chunk.length;
  let rest=chunk;
  if(this.firstBytes<this.head){const part=rest.subarray(0,this.head-this.firstBytes);this.first.push(part);this.firstBytes+=part.length;rest=rest.subarray(part.length);}
  if(rest.length===0)return;
  const room=this.limit-this.head;
  this.last.push(rest);this.lastBytes+=rest.length;
  while(this.lastBytes>room){const front=this.last[0]!,excess=this.lastBytes-room;if(front.length<=excess){this.last.shift();this.lastBytes-=front.length;this.dropped+=front.length;}else{this.last[0]=front.subarray(excess);this.lastBytes-=excess;this.dropped+=excess;}}
 }
 bytes(marker:(dropped:number)=>string):Buffer{
  return this.dropped===0?Buffer.concat([...this.first,...this.last]):Buffer.concat([...this.first,Buffer.from(marker(this.dropped)),...this.last]);
 }
}

/** ✂️ The marker a dropped middle leaves in a captured stream, in both languages. */
export const remoteDroppedMarkerV1=(dropped:number):string=>`\n[${remoteOperationTextV1("en","cause.dropped",{bytes:dropped})} / ${remoteOperationTextV1("de","cause.dropped",{bytes:dropped})}]\n`;

const ANSI=/\u001b\[[0-9;]*m/gu;
const LOAD=/^(?:error|SyntaxError|ReferenceError|TypeError|ResolveMessage|BuildMessage)\b[^\n]*$/mu;
const RAN=/^\((?:pass|fail|skip|todo)\) /mu;

/** 🩻️ Reads the cause of a failed run out of how the child ended and what it printed: the budget or a cancel first, then a signal (the real one, else the one a status above 128 names), then the first failing test with its error, then an error before any test ran (a file that does not load), else the bare status and the fact that the output explains nothing. Pure; the end of each stream is what counts.
 * @see ../🧪️tests/cause.json the vectors, ../🧪️tests/cause.py the independent oracle */
export function remoteCauseV1(input:Readonly<{exitCode:number;signal?:string|null;timedOut?:boolean;cancelled?:boolean;stdout:string;stderr:string;mode?:string}>):RemoteCauseV1{
 const make=(kind:RemoteCauseKindV1,key:string,variables:Readonly<Record<string,string|number>>,signal:string|null,test?:Readonly<{name:string;detail:string}>):RemoteCauseV1=>Object.freeze({kind,exitCode:input.exitCode,signal,...test===undefined?{}:{test},en:remoteOperationTextV1("en",key,variables),de:remoteOperationTextV1("de",key,variables)});
 if(input.cancelled===true)return make("cancelled","cause.cancelled",{code:input.exitCode},null);
 if(input.timedOut===true)return make("timeout","cause.timeout",{code:input.exitCode},null);
 const signal=input.signal??remoteSignalOfV1(input.exitCode);
 if(signal!==null&&signal!==undefined)return make("signal","cause.signal",{signal,code:input.exitCode,source:input.signal===undefined||input.signal===null?"derived":"observed"},signal);
 const text=(input.stderr+"\n"+input.stdout).replace(ANSI,""),failures=testFileFailuresV1(input.mode??"bun",text)?.failures[0];
 if(failures!==undefined)return make("failing-test","cause.failing-test",{name:failures.name,detail:failures.detail===""?"-":failures.detail,code:input.exitCode},null,failures);
 const printed=text.trim()!=="",load=LOAD.exec(text)?.[0];
 if(load!==undefined&&!RAN.test(text))return make("no-test-ran","cause.no-test-ran",{detail:load.trim().slice(0,300),code:input.exitCode},null);
 return make("exit",printed?"cause.exit-printed":"cause.exit-silent",{code:input.exitCode,lines:printed?text.trim().split("\n").length:0},null);
}
