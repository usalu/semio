import {constants,copyFileSync,existsSync,mkdirSync,realpathSync,statSync} from "node:fs";
import {dirname,join} from "node:path";

/** 📥️ Copies the declared inputs of a land overlay from the live tree: a folder is cloned, a file is copied below its folders; what the overlay already holds (a staged top folder cloned whole) is kept and what the live tree lacks is skipped. Copies, never links, so a staged write to an input stays in the overlay.
 * @see ../🧬️schema/🔣️.json */
export async function landCopyInputsV1(root:string,overlay:string,inputs:readonly string[],clone:(source:string,target:string,signal?:AbortSignal)=>Promise<void>,signal?:AbortSignal):Promise<void>{
 for(const name of inputs){
  const source=join(root,name),target=join(overlay,name);
  if(!existsSync(source)||existsSync(target))continue;
  if(statSync(source).isDirectory())await clone(source,target,signal);
  else{mkdirSync(dirname(target),{recursive:true});copyFileSync(source,target,constants.COPYFILE_FICLONE);}
 }
}

/** 🧭️ Whether a path of the live checkout is present in a land overlay: at or below a cloned root or a declared input, or a file at the top that the root files carry. */
export function landOverlayHoldsV1(path:string,overlay:Readonly<{roots:readonly string[];rootFiles:readonly string[];inputs:readonly string[]}>):boolean{
 const within=(base:string):boolean=>path===base||path.startsWith(base+"/");
 return overlay.roots.some(within)||overlay.inputs.some(within)||(!path.includes("/")&&(overlay.rootFiles.includes("*")||overlay.rootFiles.includes(path)));
}

/** 🔎️ The files a failing test could not open (`ENOENT` naming a path below the overlay) that the live tree holds: the checkout files the overlay lacks, so the land policy (`overlay.inputs`) must declare them. The overlay is built before any test is chosen and tests read paths they compute, so what they read is learned from the failure that names it, never guessed from their sources. Sorted, each once; files below `.cache` and `node_modules` never count.
 * @see ../🧬️schema/🔣️.json */
export function landMissingInputsV1(output:string,overlay:string,root:string,exists:(path:string)=>boolean=existsSync):readonly string[]{
 const bases=new Set([overlay.replace(/[\\/]+$/u,"")]);
 try{bases.add(realpathSync(overlay));}catch{}
 const found=new Set<string>();
 for(const match of output.matchAll(/ENOENT[^'"\n]*['"]([^'"\n]+)['"]/gu)){
  const path=match[1]!,base=[...bases].find(candidate=>path.startsWith(candidate+"/")||path.startsWith(candidate+"\\"));
  if(base===undefined)continue;
  const relative=path.slice(base.length+1).split("\\").join("/"),segments=relative.split("/");
  if(segments[0]===".cache"||segments.includes("node_modules"))continue;
  if(!exists(path)&&exists(join(root,relative)))found.add(relative);
 }
 return Object.freeze([...found].sort());
}
