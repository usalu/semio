import {chmod,lstat} from "node:fs/promises";

/** 🔏️ Applies `mode` to `path` only when it is a regular file and not a link: a directory that would take a file mode (such as 0o666) loses its search bit and every child of it then fails with `EACCES`, and a link would carry the mode to its target. Returns whether the mode was applied; a missing path, a directory and a link are left as they are and answer `false`.
 * @see ./🐍️.py the independent reading of the same rule
 * @see ./🧬️vectors.json the shared vectors */
export async function chmodFileOnlyV1(path:string,mode:number):Promise<boolean>{
 const info=await lstat(path).catch(()=>undefined);
 if(info===undefined||!info.isFile())return false;
 return chmod(path,mode).then(()=>true,()=>false);
}
