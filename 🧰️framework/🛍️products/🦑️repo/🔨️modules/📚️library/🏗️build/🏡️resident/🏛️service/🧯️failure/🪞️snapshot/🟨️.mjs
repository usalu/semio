import {lstatSync,realpathSync} from "node:fs";
import {dirname,isAbsolute,join,relative,sep} from "node:path";

/** 🪞️ A missing source import in a held cut whose matching live file exists requires a fresh cut. */
export function snapshotOwnerMissingV1(error,{liveRoot,snapshotRoot}){
 if(typeof liveRoot!=="string"||typeof snapshotRoot!=="string")return undefined;
 for(let depth=0;error&&typeof error==="object"&&depth<8;depth++,error=error.cause){
  if(error.code!=="BUILD_SOURCE_UNPARSEABLE"||error.unresolvedImport!==true||typeof error.source!=="string")continue;
  const target=/Cannot find module '([^']+)'/u.exec(String(error.message??""))?.[1];
  if(!target||!isAbsolute(target))continue;
  const importer=relative(snapshotRoot,error.source),missing=relative(snapshotRoot,target);
  if([importer,missing].some(path=>path===""||path.split(sep)[0]===".."||isAbsolute(path)))continue;
  try{lstatSync(target);continue;}catch(e){if(e?.code!=="ENOENT"&&e?.code!=="ENOTDIR")continue;}
  try{
   const within=(root,path)=>{const part=relative(root,path);return part!==""&&part.split(sep)[0]!==".."&&!isAbsolute(part);};
   const cut=realpathSync(snapshotRoot),live=realpathSync(liveRoot),source=realpathSync(error.source),counterpart=join(liveRoot,missing);
   if(!within(cut,source)||!lstatSync(counterpart).isFile()||!within(live,realpathSync(counterpart)))continue;
   let parent=dirname(target),physical;
   for(;;){try{physical=realpathSync(parent);break;}catch{const next=dirname(parent);if(next===parent)break;parent=next;}}
   if(physical!==cut&&!within(cut,physical??""))continue;
   return {importer,missing};
  }catch{}
 }
 return undefined;
}
