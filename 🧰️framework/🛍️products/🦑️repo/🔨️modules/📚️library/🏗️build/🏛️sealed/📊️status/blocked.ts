import{lstatSync,realpathSync}from"node:fs";
import{join}from"node:path";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const limits=schema.definitions.BlockedLocation.properties;
const portablePath=new RegExp(limits.path.pattern,"u");

export type SealedBlockedLocationV1=Readonly<{path:string;line:number;column:number}>;

function coordinate(value:unknown,minimum:number,maximum:number):value is number{
 return typeof value==="number"&&Number.isSafeInteger(value)&&value>=minimum&&value<=maximum;
}

/** 📍 Projects only a portable repository path and bounded coordinates. */
export function sealedBlockedLocationOfV1(value:unknown):SealedBlockedLocationV1|undefined{
 if(value===null||typeof value!=="object"||Object.keys(value).length!==3)return undefined;
 const {path,line,column}=value as Record<string,unknown>;
 if(typeof path!=="string"||path.length>limits.path.maxLength||!portablePath.test(path)
  ||!coordinate(line,limits.line.minimum,limits.line.maximum)||!coordinate(column,limits.column.minimum,limits.column.maximum))return undefined;
 return {path,line,column};
}

/** 🔏 Selects one diagnostic location whose path names a physical file below the supplied checkout. */
export function verifiedSealedBlockedLocationV1(root:string,rows:readonly Readonly<{path:string;line:number;column:number}>[]):SealedBlockedLocationV1|undefined{
 let physical:string;
 try{physical=realpathSync.native(root);}catch{return undefined;}
 for(const {path,line,column} of rows){
  const location=sealedBlockedLocationOfV1({path,line,column});
  if(location===undefined)continue;
  const full=join(physical,...path.split("/"));
  try{if(lstatSync(full).isFile()&&realpathSync.native(full)===full)return location;}catch{}
 }
 return undefined;
}
