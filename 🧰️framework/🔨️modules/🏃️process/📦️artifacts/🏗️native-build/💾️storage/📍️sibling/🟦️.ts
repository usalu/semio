import{basename,dirname,join,resolve}from"node:path";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
const protocol=schema.definitions.Protocol.const,pattern=new RegExp(protocol.hashPattern,"u");
/** 📍️ The authored placement protocol of a funded child image: the separator, the hash pattern and the mount directory.
 * @see ./🧬️schema/🔣️.json */
export const NATIVE_STORAGE_SIBLING_V1=protocol;
/** 📍️ Returns the host-level sibling directory `<parent directory>-<hash>` of a funded child: the single resolver of where a child lives. Pure and language-agnostic.
 * @see ./🧪️tests/🟦️.ts */
export function nativeStorageSiblingDirectoryV1(parentDirectory:string,hash:string):string{
 if(typeof hash!=="string"||!pattern.test(hash))throw Error("Native storage sibling hash must match "+protocol.hashPattern);
 const parent=resolve(parentDirectory),name=basename(parent);if(!name||parent===dirname(parent))throw Error("Native storage sibling requires a named parent directory");
 return join(dirname(parent),name+protocol.separator+hash);
}
/** 🔎️ Reads the hash of a sibling directory of the parent, `undefined` for anything else (below the parent, the parent itself, a foreign or malformed name). Pure and language-agnostic. */
export function nativeStorageSiblingHashV1(parentDirectory:string,directory:string):string|undefined{
 const parent=resolve(parentDirectory),child=resolve(directory),prefix=basename(parent)+protocol.separator;
 if(dirname(child)!==dirname(parent)||!basename(child).startsWith(prefix))return undefined;
 const hash=basename(child).slice(prefix.length);return pattern.test(hash)?hash:undefined;
}
/** 🚧️ Refuses every child directory that is not the sibling of its parent: nothing funded lives below the parent directory or its mounted root. Returns the hash. */
export function requireNativeStorageSiblingV1(parentDirectory:string,directory:string):string{
 const hash=nativeStorageSiblingHashV1(parentDirectory,directory);if(hash===undefined)throw Error("Native storage child must be the sibling "+basename(resolve(parentDirectory))+protocol.separator+"<hash> of its parent directory");
 return hash;
}
/** 📂️ Names the parent directory of a mounted parent root `<parent directory>/m`; any other root is refused. */
export function nativeStorageSiblingParentDirectoryV1(parentRoot:string):string{
 const root=resolve(parentRoot);if(basename(root)!==protocol.mountDirectory)throw Error("Native storage sibling parent root must be the mount directory of its image");return dirname(root);
}
/** 🔗️ True when a mount point is the mounted root `<sibling>/m` of a funded child of the parent root; the kernel mount table shows children there, never below the parent root. */
export function nativeStorageSiblingMountOfV1(parentRoot:string,mountPoint:string):boolean{
 const root=resolve(parentRoot);if(basename(root)!==protocol.mountDirectory)return false;
 const mount=resolve(mountPoint);return basename(mount)===protocol.mountDirectory&&nativeStorageSiblingHashV1(dirname(root),dirname(mount))!==undefined;
}
