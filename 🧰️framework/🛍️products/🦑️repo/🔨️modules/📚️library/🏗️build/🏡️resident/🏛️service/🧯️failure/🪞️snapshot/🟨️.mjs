import {lstatSync} from "node:fs";
import {isAbsolute,join,relative,sep} from "node:path";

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
  try{if(lstatSync(join(liveRoot,missing)).isFile())return {importer,missing};}catch{}
 }
 return undefined;
}
