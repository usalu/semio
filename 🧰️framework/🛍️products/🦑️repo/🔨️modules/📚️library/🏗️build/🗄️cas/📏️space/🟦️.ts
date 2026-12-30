import {lstatSync} from "node:fs";
import {lstat} from "node:fs/promises";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const RULE=schema.definitions.Rule.const;

/** 📏️ What `stat` says about the size of one file: its content bytes and, where the platform counts them, the blocks it takes. */
export type CasSpaceStatsV1=Readonly<{size:number;blocks?:number}>;
/** ⚖️ The two measures of stored data: `bytes` taken on the file system, which every limit decides by, and `contentBytes`, what a reader gets; without `contentBytes` the content was not measured. @see ./🧬️schema/🔣️.json */
export type CasMeasuredV1=Readonly<{bytes:number;contentBytes?:number}>;

/** 💽️ The bytes a file takes in the store, the only place that knows the rule: its blocks, so a file the file system compresses or keeps sparse counts what it really takes. Its content bytes stand in where no block count exists (Windows: by platform name; any status without the field) and where a file with content reports no block at all (data kept inside the file record, or not yet written out), which never counts less than the content.
 * @see ./🧪️tests/🔣️.json
 * @see https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/sys_stat.h.html */
export function casSpaceTakenV1(info:CasSpaceStatsV1,platform:string=process.platform):number{
 const blocks=info.blocks;
 if((RULE.withoutBlocks as readonly string[]).includes(platform)||blocks===undefined||!Number.isSafeInteger(blocks)||blocks<0||blocks===0&&info.size>0)return info.size;
 return blocks*RULE.blockBytes;
}

/** 📥️ The bytes the file just placed at `path` takes; `contentBytes`, what was written to it, when it has left again already. */
export const casSpaceOfFileV1=(path:string,contentBytes:number):Promise<number>=>lstat(path).then(info=>casSpaceTakenV1(info),()=>contentBytes);

/** 📥️ {@link casSpaceOfFileV1} for callers that cannot await. */
export function casSpaceOfFileSyncV1(path:string,contentBytes:number):number{
 try{return casSpaceTakenV1(lstatSync(path));}catch{return contentBytes;}
}
