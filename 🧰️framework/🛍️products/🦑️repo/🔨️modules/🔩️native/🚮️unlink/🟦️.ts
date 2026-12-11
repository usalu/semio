import {lstat,unlink} from "node:fs/promises";

/** 🚮️ Unlinks one leaf of the cache (a file, a symbolic link or any other non-directory) without ever following a link or touching a directory; a leaf that is already gone is a success, a directory is refused with `EISDIR`.
 * @see ./🧪️tests/🟦️.ts */
export async function unlinkOwnedLeafV1(path:string):Promise<void>{
 let directory:boolean;
 try{directory=(await lstat(path)).isDirectory();}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;}
 if(directory)throw Object.assign(new Error(`EISDIR: refusing to unlink the directory ${path}`),{code:"EISDIR",path});
 try{await unlink(path);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
}