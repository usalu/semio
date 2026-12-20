/** 🗃️ The quarantine layout of the replica: where the bytes it set aside are kept (`<directory>/<ms>-<digest>/<name>`), whatever the depth of their source; the original path is recorded in the manifest of the folder.
 * @see ./🧬️schema/🔣️.json
 * @see ./🐍️.py */
import {createHash} from "node:crypto";
import {copyFile,mkdir,readFile,writeFile} from "node:fs/promises";
import {basename,dirname,join} from "node:path";

/** 📌️ The layout policy, bound into the code snapshot at promotion time and never read from the schema while the module loads (a replica that is behind may hold this code next to an old schema file); the test of this module proves it equals `Policy`.
 * @see ./🧬️schema/🔣️.json `Policy` */
export const LOST_LAYOUT_POLICY_V1=Object.freeze({version:1,directory:".cache/f/lost",digestCharacters:12,maximumNameCharacters:80,manifestName:".lost.json",reservedPrefix:"_",zeroMilliseconds:"0000000000000"});
const lostPolicy=LOST_LAYOUT_POLICY_V1;

/** 🗃️ Where the replica keeps the bytes it set aside for `path` and the loss caused by `hlc`: the folder `<ms>-<digest>` below `lost/` and the file name cut to its last `maximumNameCharacters` characters, so the depth of the source never reaches the location; the original path is in the manifest of the folder.
 * @see ../🗃️lost-layout/🧬️schema/🔣️.json */
export function lostLocationV1(hlc:string,path:string):Readonly<{folder:string;name:string;relative:string}>{
 const first=hlc.split("-")[0]??"",ms=/^[0-9]{13}$/u.test(first)?first:lostPolicy.zeroMilliseconds,digest=createHash("sha256").update(`${hlc}\n${path}`).digest("hex").slice(0,lostPolicy.digestCharacters);
 const base=path.split("/").at(-1)!,name=Array.from(base===lostPolicy.manifestName?`${lostPolicy.reservedPrefix}${base}`:base).slice(-lostPolicy.maximumNameCharacters).join(""),folder=`${ms}-${digest}`;
 return {folder,name,relative:`${lostPolicy.directory}/${folder}/${name}`};
}

/** 🗃️ The location a `lost` field of an event names, relative to `.cache/f`: `lost/<ms>-<digest>/<name>`. */
export function lostEventPathV1(hlc:string,path:string):string{const {folder,name}=lostLocationV1(hlc,path);return `lost/${folder}/${name}`;}

/** 🗃️ The file under `lost` (`lostRoot` is `replica.paths.lost`) that keeps the bytes of `path` for the loss caused by `hlc`. */
export function lostCopyV1(lostRoot:string,hlc:string,path:string):string{const {folder,name}=lostLocationV1(hlc,path);return join(lostRoot,folder,name);}

/** 🗃️ Keeps the bytes of `source` for the loss `hlc` of `path` in the folder of the layout below `lostRoot` (`copy` copies, `link` writes the target text of a link instead) and writes the folder's manifest with the original path, so the location never carries it; answers the kept file. */
export async function lostKeepV1(lostRoot:string,hlc:string,path:string,origin:string,source:Readonly<{file:string}|{text:string}>):Promise<string>{
 const copy=lostCopyV1(lostRoot,hlc,path);
 await mkdir(dirname(copy),{recursive:true});
 if("file" in source)await copyFile(source.file,copy);else await writeFile(copy,source.text);
 const bytes=await readFile(copy);
 await writeFile(join(dirname(copy),lostPolicy.manifestName),`${JSON.stringify({version:1,path,hlc,origin,name:basename(copy),bytes:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex")})}\n`);
 return copy;
}
