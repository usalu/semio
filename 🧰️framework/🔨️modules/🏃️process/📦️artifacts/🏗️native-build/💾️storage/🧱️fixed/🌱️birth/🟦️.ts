import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import{lstatSync,mkdirSync,readdirSync,renameSync,statSync}from"node:fs";
import{basename,dirname,join}from"node:path";

/** 🌱️ Admits an interrupted creation envelope without deriving authority from its payload. */
export function nativeFixedIncompleteBirthV1(entries:readonly string[],attached:boolean):boolean{const expected=schema.definitions.IncompleteBirthRetention.const.entries;return !attached&&entries.length===expected.length&&entries.every((name,index)=>name===expected[index]);}


/** 🫥️ Whether `path` holds nothing but directories and regular files. */
function nativeFixedPlainTreeV1(path:string):boolean{for(const name of readdirSync(path)){const child=join(path,name),row=lstatSync(child);if(row.isDirectory()&&!row.isSymbolicLink()){if(!nativeFixedPlainTreeV1(child))return false;}else if(!row.isFile()||row.isSymbolicLink())return false;}return true;}

/** 🛟️ Content that writers left below the unmounted root of an unpublished birth (a cargo run writes below `m` while no image is mounted) moves whole into a sibling `<directory>-stranded-<ms>` quarantine and is never deleted, so the root is empty again and the birth can be retained; a mounted image, a link or a special entry below the root, a root on another device and an empty root change nothing. Returns the quarantine path or `undefined`.
 * @see ../🧪️tests/🌱️birth/🟦️.ts */
export function quarantineNativeFixedStrayRootV1(directory:string,root:string,attached:boolean,stamp:number=Date.now()):string|undefined{if(attached)return undefined;let names:string[];try{const row=lstatSync(root);if(!row.isDirectory()||row.isSymbolicLink()||statSync(root).dev!==statSync(directory).dev)return undefined;names=readdirSync(root);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}if(!names.length||!nativeFixedPlainTreeV1(root))return undefined;const quarantine=join(dirname(directory),`${basename(directory)}-stranded-${stamp}`);mkdirSync(quarantine);for(const name of names)renameSync(join(root,name),join(quarantine,name));return quarantine;}
