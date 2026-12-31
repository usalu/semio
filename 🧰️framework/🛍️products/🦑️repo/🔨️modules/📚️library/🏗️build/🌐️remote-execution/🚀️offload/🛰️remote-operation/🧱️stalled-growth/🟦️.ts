import native from "../../../../../🏃️process/🦀️cargo/🛤️native/🌱️growth/🧬️schema/🔣️.json" with {type:"json"};
import texts from "../../../../../../../../../🔨️modules/🏃️process/📖️texts/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const escaped=(text:string):string=>text.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&");
const pattern=(template:string):RegExp=>new RegExp(template.split(/(\{\w+\})/u).map(part=>/^\{\w+\}$/u.test(part)?`(?<${part.slice(1,-1)}>[^\\s;,]+)`:escaped(part)).join(""),"u");
const exitText=texts.messages["build.native-capacity-growth-worker-exited"].en.split("(")[0]!;
const waiting=pattern(native.definitions.GrowthMessages.const.en.waiting.split(", host ")[0]!);

/** 🧱️ Watches the output of a lent job for a compile unit that waits for memory its booking cannot get: `push` answers `true` once, when the program that books the growth has failed and the same unit waits for the `waits`th time (`🧬️schema`); `said` is then what to tell, in English and German. A growth that only takes long, with no failed program, is never ended. Pure but for its memory.
 * @see ./🧪️tests/🟦️.ts, ./🧪️tests/🐍️.py */
export function stalledGrowthV1():Readonly<{push(chunk:string):boolean;said():Readonly<{en:string;de:string}>|undefined}>{
 const waits=new Map<string,number>();
 let partial="",failed=false,found:Readonly<Record<string,string>>|undefined;
 return Object.freeze({
  push(chunk:string):boolean{
   const text=partial+chunk,end=text.lastIndexOf("\n")+1;
   partial=text.slice(end).slice(-schema.policy.longestLine);
   if(found!==undefined)return false;
   for(const line of text.slice(0,end).split("\n")){
    failed||=line.includes(exitText);
    const row=waiting.exec(line)?.groups;
    if(row===undefined)continue;
    const count=(waits.get(row.unit!)??0)+1;waits.set(row.unit!,count);
    if(failed&&count>=schema.policy.waits){found={...row,wanted:row.predicted!};return true;}
   }
   return false;
  },
  said(){
   if(found===undefined)return undefined;
   const filled=(language:"en"|"de"):string=>schema.messages[language].replace(/\{(\w+)\}/gu,(_,name:string)=>found![name]??"");
   return {en:filled("en"),de:filled("de")};
  },
 });
}
