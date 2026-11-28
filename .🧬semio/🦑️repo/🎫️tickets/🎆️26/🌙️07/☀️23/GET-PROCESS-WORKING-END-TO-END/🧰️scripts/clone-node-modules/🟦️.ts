import {cpSync,lstatSync,mkdirSync,readdirSync,readlinkSync,realpathSync,rmSync,symlinkSync} from "node:fs";
import {join,sep} from "node:path";

/** 🧬 Gives a cloned checkout its own `node_modules`: dereferences a symlinked store, copies it (copy on write where the volume supports it) and repoints every absolute workspace link from the source root to the clone root. The shared content-addressed store is only read, never written: linking through the clone's `node_modules` would rewrite the links of the source root. See `/Users/ueli/Documents/semio/CLAUDE.md` (multi-root, no shared mutable state). */
export function cloneNodeModulesV1(source:string,clone:string):number{
 const origin=join(source,"node_modules"),target=join(clone,"node_modules");
 if(lstatSync(target,{throwIfNoEntry:false})!==undefined)rmSync(target,{recursive:true,force:true});
 mkdirSync(clone,{recursive:true});cpSync(realpathSync(origin),target,{recursive:true,mode:1,verbatimSymlinks:true});
 if(lstatSync(target).isSymbolicLink())throw Error("clone.node-modules.shared-store");
 return repointWorkspaceLinksV1(target,source,clone);
}

/** 🔗 Repoints the absolute symlinks below `modules` that start with `from` to `to`; refuses a symlinked `modules` so a shared store can never be rewritten. */
export function repointWorkspaceLinksV1(modules:string,from:string,to:string):number{
 if(lstatSync(modules).isSymbolicLink())throw Error("repoint.node-modules.symlink");
 let count=0;
 const walk=(directory:string)=>{for(const name of readdirSync(directory)){const path=join(directory,name),row=lstatSync(path);if(row.isSymbolicLink()){const link=readlinkSync(path);if(link.startsWith(from+sep)){rmSync(path);symlinkSync(to+link.slice(from.length),path);count++;}}else if(row.isDirectory()&&name.startsWith("@"))walk(path);}};
 walk(modules);return count;
}
