import {createHash} from "node:crypto";
import {readFileSync,realpathSync,statSync} from "node:fs";
import {isAbsolute,relative,resolve,sep} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const rule=schema.$defs.Inventory,maximum=schema.$defs.FileMaximumBytes.const,required=rule.allOf.map(row=>row.contains.const);
/** 🧬️ Reads the closed, bounded source inventory from the currently observed Warden schema. */
export function wardenSourceInventoryV1(value:unknown):readonly string[]{
 const paths=(value as {definitions?:{Sources?:{const?:unknown}}}|null)?.definitions?.Sources?.const;
 if(!Array.isArray(paths)||paths.length<rule.minItems||paths.length>rule.maxItems||paths.some(path=>typeof path!=="string"||path.length<1||path.length>rule.items.maxLength||path.startsWith("/")||/[?#%\\]/u.test(path))||new Set(paths).size!==paths.length||required.some(path=>!paths.includes(path)))throw Error("Invalid warden source inventory");
 return paths;
}
const bounded=(path:string):Buffer=>{const stat=statSync(path);if(!stat.isFile()||stat.size>maximum)throw Error("Invalid warden source file");const bytes=readFileSync(path);if(bytes.length>maximum)throw Error("Warden source file too large");return bytes;};
/** 🔐️ Hashes the current ordered inventory with workspace containment and a stable inventory read. */
export function wardenSourceDigestV1(schemaFile:string,loopDirectory:string,workspace:string):string{
 const root=realpathSync(workspace),inside=(path:string)=>{const actual=realpathSync(path),part=relative(root,actual);if(part===".."||part.startsWith(".."+sep)||isAbsolute(part))throw Error("Warden source escapes workspace");return actual;},file=inside(schemaFile),before=bounded(file),paths=wardenSourceInventoryV1(JSON.parse(before.toString("utf8"))),hash=createHash("sha256");
 if(inside(resolve(loopDirectory,"../🧬️schema/🔣️.json"))!==file)throw Error("Wrong warden inventory owner");
 for(const path of paths)hash.update(bounded(inside(resolve(loopDirectory,path))));
 if(!before.equals(bounded(file)))throw Error("Warden inventory changed during observation");
 return hash.digest("hex").slice(0,16);
}
