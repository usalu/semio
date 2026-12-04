import {appendFileSync,mkdirSync,renameSync,statSync} from "node:fs";
import {dirname} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🗞️ The current and previous segments of a bounded compiler history. */
export function unitHistoryFilesV1(file:string):[string,string]{
 const old=file.endsWith(".jsonl")?file.slice(0,-6)+".1.jsonl":file+".1";
 return[file,old];
}

/** 📝️ Appends one observed event and rotates the current segment at its authored limit. */
export function appendUnitHistoryV1(file:string,line:string):void{
 const maximum=schema.definitions.Policy.const.lookups.maximumFileBytes;
 const bytes=Buffer.byteLength(line)+1;
 if(bytes>maximum)return;
 mkdirSync(dirname(file),{recursive:true});
 try{if(statSync(file).size+bytes>maximum)renameSync(file,unitHistoryFilesV1(file)[1]);}
 catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
 appendFileSync(file,line+"\n");
}
