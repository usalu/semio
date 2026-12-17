import {createHash} from "node:crypto";
import {isAbsolute,join,relative,resolve,sep,dirname,basename} from "node:path";
import schema from "../../../../../⚡️caching/📦️artifacts/💾️storage/🧬️schema/🔣️.json" with {type:"json"};

/** 🧬️ Recognizes only an exact owner-derived TypeScript artifact output link. */
export function generatedTypescriptLinkV1(root:string,path:string,target:string,products:readonly string[]):boolean{
 if(!isAbsolute(root)||resolve(root)!==root||!isAbsolute(path)||resolve(path)!==path||!isAbsolute(target)||resolve(target)!==target)return false;
 let packageRoot:string,modes:readonly string[];
 if(basename(path)==="dist"){packageRoot=dirname(path);modes=["prototype","release"];}
 else if(basename(dirname(path))==="📤️dist"&&["prototype","release"].includes(basename(path))){packageRoot=dirname(dirname(path));modes=[basename(path)];}
 else return false;
 const owner=relative(root,packageRoot);if(!owner||isAbsolute(owner)||owner===".."||owner.startsWith(".."+sep))return false;
 const key=createHash("sha256").update(owner.split(sep).join("/")).digest("hex").slice(0,32);
 return products.some(product=>isAbsolute(product)&&resolve(product)===product&&modes.some(mode=>target===join(product,schema.definitions.Protocol.const.namespace,key,mode,"out")));
}
