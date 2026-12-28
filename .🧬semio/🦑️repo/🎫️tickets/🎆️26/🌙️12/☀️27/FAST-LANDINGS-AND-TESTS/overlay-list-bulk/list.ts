import {closeSync,constants,lstatSync,openSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {runtimeNativeSystemV1} from "../../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🧲️native/🟦️.ts";
import {runtimeNativeLibcV1} from "../../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🧲️native/📚️libc/🟦️.ts";

/** 📇️ One entry of a folder: its name, whether it is a folder (a link never is) and its change time in milliseconds, undefined when it vanished before it was read. */
export type LandFolderEntryV1=Readonly<{name:string;folder:boolean;changed?:number}>;
/** 📇️ Lists one folder; undefined when it cannot be read. */
export type LandFolderListV1=(path:string)=>readonly LandFolderEntryV1[]|undefined;

/** 🐢️ The listing of every system: `readdir` and one `lstat` per entry. */
export const landStatFolderV1:LandFolderListV1=path=>{
 try{return readdirSync(path,{withFileTypes:true}).map(entry=>{const changed=lstatSync(join(path,entry.name),{throwIfNoEntry:false})?.ctimeMs;return {name:entry.name,folder:entry.isDirectory(),...changed===undefined?{}:{changed}};});}catch{return undefined;}
};

const bulk={"version":1,"attributeGroups":5,"returnedAttributes":2147483648,"name":1,"objectType":8,"changeTime":2048,"folderType":2,"bufferBytes":65536};
const open=()=>{
 const system=runtimeNativeSystemV1(),library=system.dlopen(runtimeNativeLibcV1(),{getattrlistbulk:{args:["i32","ptr","ptr","u64","u64"],returns:"i32"}});
 const wanted=Buffer.alloc(24);wanted.writeUInt16LE(bulk.attributeGroups,0);wanted.writeUInt32LE((bulk.returnedAttributes|bulk.name|bulk.objectType|bulk.changeTime)>>>0,4);
 return {system,library,wanted};
};
let native:ReturnType<typeof open>|undefined,shared:Buffer|undefined;

/** 🐇️ The bulk listing of macOS over `getattrlistbulk(2)`, with `bufferBytes` per call; undefined on other systems and on any error.
 * @see https://keith.github.io/xcode-man-pages/getattrlistbulk.2.html */
export function landBulkFolderV1(path:string,bufferBytes:number=bulk.bufferBytes):readonly LandFolderEntryV1[]|undefined{
 if(process.platform!=="darwin")return undefined;
 let descriptor:number|undefined;
 try{
  native??=open();
  const {system,library,wanted}=native,buffer=bufferBytes===bulk.bufferBytes?(shared??=Buffer.alloc(bufferBytes)):Buffer.alloc(bufferBytes),entries:LandFolderEntryV1[]=[];
  descriptor=openSync(path,constants.O_RDONLY|constants.O_DIRECTORY|constants.O_NOFOLLOW);
  for(;;){
   const count=Number(library.symbols.getattrlistbulk!(descriptor,system.ptr(wanted),system.ptr(buffer),BigInt(buffer.length),0n));
   if(count<0)return undefined;
   if(count===0)return entries;
   for(let index=0,at=0;index<count;index++){
    const length=buffer.readUInt32LE(at),returned=buffer.readUInt32LE(at+4);
    let field=at+24;
    if((returned&bulk.name)===0||(returned&bulk.objectType)===0||(returned&bulk.changeTime)===0)return undefined;
    const start=field+buffer.readInt32LE(field),name=buffer.toString("utf8",start,start+buffer.readUInt32LE(field+4)-1);field+=8;
    const folder=buffer.readUInt32LE(field)===bulk.folderType;field+=4;
    entries.push({name,folder,changed:Number(buffer.readBigInt64LE(field))*1000+Number(buffer.readBigInt64LE(field+8))/1e6});
    at+=length;
   }
  }
 }catch{return undefined;}
 finally{if(descriptor!==undefined)closeSync(descriptor);}
}

/** 📇️ The listing port: the bulk listing where it answers, else `readdir` and `lstat`. */
export const landListFolderV1:LandFolderListV1=path=>landBulkFolderV1(path)??landStatFolderV1(path);
