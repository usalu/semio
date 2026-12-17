import{constants,openSync,closeSync,fstatSync,lstatSync,readFileSync}from"node:fs";
import{validateJsonSchemaSubset}from"../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧬️schema/🔣️.json"with{type:"json"};

/** 🔎️ Reads only a bounded Products receipt under its shared image reader; a match is an observation, never admission or proof of its journal. */
export async function inspectProductsChargeV1(file:string,expected:number,reader:{run<T>(body:()=>T):Promise<T>}):Promise<Readonly<{status:"current"|"stale"|"unknown"}>>{
 return reader.run(()=>{
  let fd:number|undefined;try{const before=lstatSync(file),flags=constants.O_RDONLY|(constants.O_NOFOLLOW??0);if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1||before.size>2048)return{status:"unknown"};fd=openSync(file,flags);const opened=fstatSync(fd);if(opened.dev!==before.dev||opened.ino!==before.ino||opened.size!==before.size)return{status:"unknown"};const value=JSON.parse(readFileSync(fd,"utf8"));const after=fstatSync(fd),named=lstatSync(file);if(after.dev!==named.dev||after.ino!==named.ino||after.size!==opened.size||after.mtimeMs!==opened.mtimeMs||validateJsonSchemaSubset(schema,value).length||value.owner!=="repository:products-store")return{status:"unknown"};return{status:value.bytes===expected?"current":"stale"};}catch{return{status:"unknown"};}finally{if(fd!==undefined)closeSync(fd);}
 });
}
