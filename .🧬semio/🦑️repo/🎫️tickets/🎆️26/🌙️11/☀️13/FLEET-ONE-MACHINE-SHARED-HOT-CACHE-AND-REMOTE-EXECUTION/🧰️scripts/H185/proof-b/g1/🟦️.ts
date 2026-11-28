import {readdirSync,readFileSync,statSync} from "node:fs";
import {join,relative,sep} from "node:path";
import schema from "../g3/🔣️.json" with {type:"json"};

const MESSAGES=schema.definitions.Messages.const;
/** 🧱️ The raw blocking primitive the law looks for: its pattern, the roots below the repository root, the file extensions and the path fragments that are skipped (schema `Primitive`). */
export const WAIT_PRIMITIVE_V1=schema.definitions.Primitive.const;
/** 📒️ Every site of the build system that blocks a thread with a raw primitive, with its kind, how it is bounded and what is open about it (schema `Sites`). */
export const WAIT_SITES_V1=schema.definitions.Sites.const;
/** 🔁️ Every file below the process tree that loops without an end condition of its own or arms a timer, classified: a real wait has a declared bound, a scan or a timer is no wait, and what is not yet read says so (`unreviewed`).
 * @see ./🧬️schema/🔣️.json `Loops` */
export const WAIT_LOOPS_V1=schema.definitions.Loops.const;
/** ⏳️ Who holds what a wait ended on: the process, when it started, its command and how long it has held. */
export type WaitHolderV1=Readonly<{pid:number;start:string;command:string;ageSeconds:number}>;

/** ⏳️ Whether a wait that began at `startedMs` has run past its declared bound; a pure function of the clock it is given. */
export function waitExpiredV1(startedMs:number,nowMs:number,boundMilliseconds:number):boolean{return nowMs-startedMs>=boundMilliseconds;}

/** 🗣️ The typed, bilingual message of an expired wait: what waited, for how long, who holds it (pid, start, command, age) and the next action. Without a holder the pid fields read as unknown, the sentence stays complete. */
export function describeWaitExpiredV1(language:"en"|"de",facts:Readonly<{what:string;boundMilliseconds:number;holder?:WaitHolderV1}>):string{
 const texts=MESSAGES[language],holder=facts.holder;
 return texts.waitExpired.replace("{what}",facts.what).replace("{boundSeconds}",String(Math.round(facts.boundMilliseconds/1000))).replace("{pid}",holder===undefined?texts.holderUnknown:String(holder.pid)).replace("{start}",holder?.start??texts.holderUnknown).replace("{age}",holder===undefined?texts.holderUnknown:String(holder.ageSeconds)).replace("{command}",holder?.command??texts.holderUnknown);
}

/** 🚨️ The error of an expired wait: both language texts, the holder and the bound as fields; the message holds English then German. */
export class WaitExpiredErrorV1 extends Error{
 constructor(readonly facts:Readonly<{what:string;boundMilliseconds:number;holder?:WaitHolderV1}>){super(`${describeWaitExpiredV1("en",facts)}\n${describeWaitExpiredV1("de",facts)}`);this.name="WaitExpiredErrorV1";}
}

/** 🔭️ The files below `root` that call the raw blocking primitive: the observation behind the law. */
export function findWaitPrimitiveFilesV1(root:string):readonly string[]{return findPatternFilesV1(root,new RegExp(WAIT_PRIMITIVE_V1.pattern,"u"));}

/** 🔭️ The files below the roots of the primitive law that match `pattern`: the observation behind the loop and timer registry. */
export function findPatternFilesV1(root:string,pattern:RegExp):readonly string[]{
 const found:string[]=[];
 const walk=(directory:string):void=>{
  let names:string[]=[];try{names=readdirSync(directory);}catch{return;}
  for(const name of names){
   if(WAIT_PRIMITIVE_V1.skipped.some(fragment=>name.includes(fragment)))continue;
   const path=join(directory,name);let info;try{info=statSync(path);}catch{continue;}
   if(info.isDirectory())walk(path);
   else if(WAIT_PRIMITIVE_V1.extensions.some(extension=>name.endsWith(extension))&&pattern.test(readFileSync(path,"utf8")))found.push(relative(root,path).split(sep).join("/"));
  }
 };
 for(const base of WAIT_PRIMITIVE_V1.roots)walk(join(root,base));
 return found.sort();
}
