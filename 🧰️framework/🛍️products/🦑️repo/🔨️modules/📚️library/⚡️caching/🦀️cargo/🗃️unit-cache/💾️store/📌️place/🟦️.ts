/** 📌️ Places one record of a unit or build script run: written beside its destination and renamed into place. The temporary directory of the cache may be a volume of its own, and a rename never crosses volumes.
 * @see https://pubs.opengroup.org/onlinepubs/9799919799/functions/rename.html */
import {randomBytes} from "node:crypto";
import {renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";

const SUFFIX_V1=".tmp";

/** 🏷️ Whether a name of a record directory is a record that is still being written. */
export const isPlacementV1=(name:string):boolean=>name.endsWith(SUFFIX_V1);

/** 📥️ Writes `text` as the record of `directory` created at `createdMs`; a reader sees all of it or none of it. Answers the name of the record. */
export function placeRecordV1(directory:string,createdMs:number,text:string):string{
 const name=String(createdMs).padStart(15,"0")+"-"+randomBytes(3).toString("hex")+".json",temporary=join(directory,randomBytes(8).toString("hex")+SUFFIX_V1);
 try{writeFileSync(temporary,text);renameSync(temporary,join(directory,name));}catch(error){rmSync(temporary,{force:true});throw error;}
 return name;
}

/** 🧽️ Removes a placement whose writer died more than `maximumMilliseconds` ago. Answers whether it was removed. */
export function dropDeadPlacementV1(path:string,nowMs:number,maximumMilliseconds:number):boolean{
 try{if(nowMs-statSync(path).mtimeMs<=maximumMilliseconds)return false;rmSync(path,{force:true});return true;}catch{return false;}
}
