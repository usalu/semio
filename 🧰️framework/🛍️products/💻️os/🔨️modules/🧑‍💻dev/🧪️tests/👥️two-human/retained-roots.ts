import {realpathSync,statSync} from "node:fs";
import {isAbsolute,relative,resolve,sep} from "node:path";

export type RetainedTwoHumanRootsV1=Readonly<{workspace:string;source:string;renderer:string;output:string}>;
function inside(root:string,path:string):boolean{const part=relative(root,path);return part===""||(!part.startsWith(".."+sep)&&part!==".."&&!isAbsolute(part));}
/** 🧭 Checks physical root separation; the caller must separately hold the source and overlay authorities. */
export function retainedTwoHumanRootsV1(value:RetainedTwoHumanRootsV1):RetainedTwoHumanRootsV1{
 const physical=(path:string)=>{if(!isAbsolute(path)||resolve(path)!==path)throw Error("Absolute normalized retained browser root required");const actual=realpathSync(path);if(!statSync(actual).isDirectory())throw Error("Physical retained browser directory required");return actual;};
 const roots={workspace:physical(value.workspace),source:physical(value.source),renderer:physical(value.renderer),output:physical(value.output)};
 if(inside(roots.source,roots.workspace)||roots.workspace===roots.renderer||inside(roots.source,roots.renderer)||inside(roots.renderer,roots.source)||inside(roots.source,roots.output))throw Error("Separated retained browser roots required");
 return Object.freeze(roots);
}
/** 🧷 Resolves a witness to an existing physical file inside the retained source. */
export function retainedTwoHumanWitnessV1(source:string,path:string):string{
 if(isAbsolute(path))throw Error("Relative retained witness required");const result=realpathSync(resolve(source,path));if(!inside(source,result)||!statSync(result).isFile())throw Error("Retained source witness required");return result;
}
