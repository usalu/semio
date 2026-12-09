import {readFileSync} from "node:fs";
import {isAbsolute} from "node:path";
import {reachedFilesV1,withoutTemplatesV1,withoutTestBlocksV1} from "../../../../../🏗️build/🌐️remote-execution/🚀️offload/🗺️paths/🟦️.ts";

const USES=/\b(?:option_)?env!\s*\(\s*"(CARGO_MANIFEST_DIR|CARGO_MANIFEST_PATH|OUT_DIR)"\s*\)/gu;
const INCLUDING=/\binclude(?:_str|_bytes)?!\s*\(\s*concat!\s*\(\s*env!\s*\(\s*"(?:CARGO_MANIFEST_DIR|OUT_DIR)"\s*\)\s*,/gu;

/** 🔍️ How many places of one source text turn a manifest or output directory into a VALUE of the program (`env!("CARGO_MANIFEST_DIR")` that is not just the first part of an `include*!(concat!(...))`, whose result is a file, not a path). Such a value is baked into the compiled bytes: the machine's real directory. */
export function embeddedPathValuesV1(text:string):number{
 text=withoutTemplatesV1(text);
 const uses=[...text.matchAll(USES)].length,including=[...text.matchAll(INCLUDING)].length;
 return Math.max(0,uses-including);
}

/** 📏️ The most files the scan of one unit follows before the unit counts as embedding. */
export const REACH_LIMIT_V1=1024;
/** 🔍️ The real paths a unit's compiled bytes depend on, so the fleet key can include them: empty when no source file the compiler reads (the root source, its `mod` files, `#[path]` and `include!` targets) embeds a manifest or output directory as a value. With `tests:false` (a unit that is not a test harness) the `#[cfg(test)]` modules and the files only they reach are not read. A tree beyond {@link REACH_LIMIT_V1} files, or an unreadable file, counts as embedding (the unit is then shared only between machines with the same paths, never wrongly). */
export function pathSensitiveV1(input:Readonly<{source:string;manifest:string|undefined;cwd:string;tests?:boolean}>,read:(path:string)=>string|undefined=path=>{try{return readFileSync(path,"utf8");}catch{return undefined;}}):readonly string[]{
 const data=new Set<string>(),reached=reachedFilesV1(input.source,read,REACH_LIMIT_V1,input.manifest,{tests:input.tests!==false,data}),paths=[...new Set([input.manifest,input.cwd].filter((path):path is string=>path!==undefined&&isAbsolute(path)))].sort();
 if(reached===undefined)return paths;
 for(const file of [input.source,...reached.filter(path=>path.endsWith(".rs")&&!data.has(path))]){
  const text=read(file);if(text===undefined)return paths;
  if(embeddedPathValuesV1(input.tests===false?withoutTestBlocksV1(text):text)>0)return paths;
 }
 return [];
}
