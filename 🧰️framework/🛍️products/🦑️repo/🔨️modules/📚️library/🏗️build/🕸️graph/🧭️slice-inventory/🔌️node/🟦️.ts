import {lstat,readdir} from "node:fs/promises";
import {join} from "node:path";
import type {SlicePortsV1} from "../🟦️.ts";

/** 🔌️ The ports of the closure inventory over a directory of the file system: `list` and `stat` of workspace relative paths (`""` is the root; a vanished path answers undefined, a symbolic link is `other`), with the walk rule and the membership predicate of the caller. `onList` sees every directory that is listed, so a test or a measurement can prove which directories a read touched.
 * @see ../🟦️.ts */
export function nodeSlicePortsV1(root:string,rules:Pick<SlicePortsV1,"descends"|"member">&Partial<Omit<SlicePortsV1,"list"|"stat">>,onList?:(directory:string)=>void):SlicePortsV1{
  return{
    ...rules,
    async list(directory){
      onList?.(directory);
      try{return(await readdir(join(root,directory),{withFileTypes:true})).map(entry=>({name:entry.name,kind:entry.isSymbolicLink()?"other" as const:entry.isDirectory()?"directory" as const:entry.isFile()?"file" as const:"other" as const}));}
      catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return undefined;throw error;}
    },
    async stat(path){
      try{const status=await lstat(path===""?root:join(root,path));return{directory:status.isDirectory(),file:status.isFile(),mtimeMs:status.mtimeMs,ino:status.ino,mode:status.mode};}
      catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return undefined;throw error;}
    },
  };
}
