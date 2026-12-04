import {isAbsolute,relative} from "node:path";

/** 📦️ Addresses owned archive paths from the issued child working directory. */
export function hubArchiveArgumentsV1(operation:"create"|"restore",cwd:string,archive:string,data:string):string[]{
 const name=(path:string)=>{const value=relative(cwd,path);if(isAbsolute(value))throw Error("Hub archive paths must share a volume");return value||".";};
 return operation==="create"?["-cf",name(archive),"-C",name(data),"."]:["-xf",name(archive),"-C",name(data)];
}
