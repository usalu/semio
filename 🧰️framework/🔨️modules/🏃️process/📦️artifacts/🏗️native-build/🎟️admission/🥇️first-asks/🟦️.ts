import {existsSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {join} from "node:path";

/** 📒️ Draft of the memory that lets a refused unit keep its place: `first-asks.json` in the hint directory of the lane maps a unit key to the instant it first asked, so the broker of the next `repo cargo` round (a new process) orders the unit by that instant. apply.py puts it into the admission folder as `first-asks/ts`. */
export type FirstAsksV1=Readonly<{take:(key:string)=>number;release:(key:string)=>void}>;

export function firstAsksV1(directory:string|undefined,now:()=>number,keepMilliseconds:number):FirstAsksV1{
 const file=directory===undefined?undefined:join(directory,"first-asks.json"),rows=new Map<string,number>();
 if(file!==undefined&&existsSync(file))try{for(const [key,at] of Object.entries(JSON.parse(readFileSync(file,"utf8")) as Record<string,number>))if(Number.isFinite(at)&&now()-at<keepMilliseconds)rows.set(key,at);}catch{rows.clear();}
 const save=():void=>{if(file===undefined)return;const temporary=file+"."+process.pid+".tmp";try{writeFileSync(temporary,JSON.stringify(Object.fromEntries(rows)));renameSync(temporary,file);}catch{}};
 return Object.freeze({
  take:(key:string):number=>{const known=rows.get(key);if(known!==undefined)return known;const at=now();rows.set(key,at);save();return at;},
  release:(key:string):void=>{if(rows.delete(key))save();}
 });
}
