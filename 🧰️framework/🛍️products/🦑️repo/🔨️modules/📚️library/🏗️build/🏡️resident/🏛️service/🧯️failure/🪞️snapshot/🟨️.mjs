import {lstatSync,readFileSync,realpathSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,isAbsolute,join,relative,sep} from "node:path";
import formatStampSchema from "../../../../🧷️format-stamps/🧬️schema/🔣️.json" with {type:"json"};

const suffixes=formatStampSchema.$defs.Protocol.const.loadFailure.importMissing.suffixes;

/** 🪞️ A missing source import in a held cut requires a fresh cut when its live target exists or its verified importing source has changed. */
export function snapshotOwnerMissingV1(error,{liveRoot,snapshotRoot}){
 if(typeof liveRoot!=="string"||typeof snapshotRoot!=="string")return undefined;
 for(let depth=0;error&&typeof error==="object"&&depth<8;depth++,error=error.cause){
  if(error.code!=="BUILD_SOURCE_UNPARSEABLE"||error.unresolvedImport!==true||typeof error.source!=="string")continue;
  const target=/Cannot find module '([^']+)'/u.exec(String(error.message??""))?.[1];
  if(!target||!isAbsolute(target))continue;
  const importer=relative(snapshotRoot,error.source),missing=relative(snapshotRoot,target);
  if([importer,missing].some(path=>path===""||path.split(sep)[0]===".."||isAbsolute(path)))continue;
  try{
   const within=(root,path)=>{const part=relative(root,path);return part!==""&&part.split(sep)[0]!==".."&&!isAbsolute(part);};
   const cut=realpathSync(snapshotRoot),live=realpathSync(liveRoot),source=realpathSync(error.source);
   if(!within(cut,source))continue;
   let parent=dirname(target),physical;
   for(;;){try{physical=realpathSync(parent);break;}catch{const next=dirname(parent);if(next===parent)break;parent=next;}}
   if(physical!==cut&&!within(cut,physical??""))continue;
   let present=false;
   for(const suffix of suffixes){try{const entry=lstatSync(target+suffix);if(entry.isFile()||entry.isSymbolicLink()){present=true;break;}}catch(e){if(e?.code!=="ENOENT"&&e?.code!=="ENOTDIR")throw e;}}
   if(present)continue;
   for(const suffix of suffixes){
    const counterpart=join(liveRoot,missing+suffix);let entry;
    try{entry=lstatSync(counterpart);}catch(e){if(e?.code==="ENOENT"||e?.code==="ENOTDIR")continue;throw e;}
    if(entry.isSymbolicLink())break;
    if(!entry.isFile())continue;
    if(within(live,realpathSync(counterpart)))return {importer,missing:relative(liveRoot,counterpart)};
    break;
   }
   const current=join(liveRoot,importer),captured=lstatSync(error.source),entry=lstatSync(current),limit=formatStampSchema.$defs.Protocol.const.loadFailure.importMissing.ownerComparisonMaximumBytes;
   if(!/^[a-f0-9]{64}$/u.test(error.sha256??"")||!captured.isFile()||!entry.isFile()||captured.size>limit||entry.size>limit||!within(live,realpathSync(current)))continue;
   const digest=bytes=>createHash("sha256").update(bytes).digest("hex"),cutBytes=readFileSync(error.source),liveBytes=readFileSync(current);
   if(cutBytes.length<=limit&&liveBytes.length<=limit&&digest(cutBytes)===error.sha256&&digest(liveBytes)!==error.sha256)return {importer,missing};
  }catch{}
 }
 return undefined;
}
