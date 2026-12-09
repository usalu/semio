import{existsSync}from"node:fs";import{fileURLToPath,pathToFileURL}from"node:url";import{resolve as resolvePath}from"node:path";
const HERE=fileURLToPath(new URL(".",import.meta.url)),SET=resolvePath(HERE,"../set")+"/",BUILD="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",LIB="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const liveOf=file=>file.startsWith(SET+"build/")?BUILD+file.slice((SET+"build/").length):file.startsWith(SET+"sealed/")?BUILD+"🏛️sealed/"+file.slice((SET+"sealed/").length):file.startsWith(SET+"library/")?LIB+file.slice((SET+"library/").length):undefined;
const setOf=file=>file.startsWith(BUILD+"🏛️sealed/")?SET+"sealed/"+file.slice((BUILD+"🏛️sealed/").length):file.startsWith(BUILD)?SET+"build/"+file.slice(BUILD.length):file.startsWith(LIB)?SET+"library/"+file.slice(LIB.length):undefined;
export async function resolve(specifier,context,next){
 if(specifier==="bun:test")return{url:new URL("./bun-test.mjs",import.meta.url).href,shortCircuit:true};
 const parent=context.parentURL?decodeURIComponent(context.parentURL):"";
 if(specifier.endsWith("../../🟦️.ts")&&parent.includes("🧱️manifest"))return{url:new URL("./loader-extract.ts",import.meta.url).href,shortCircuit:true};
 if(/^\.\.?\//u.test(specifier)&&parent.startsWith("file://")){
  const from=fileURLToPath(parent),liveFrom=from.startsWith(SET)?liveOf(from):from;
  if(liveFrom!==undefined){
   const liveTarget=resolvePath(liveFrom,"..",specifier.split("?")[0]),asSet=setOf(liveTarget);
   const pick=asSet&&existsSync(asSet)?asSet:liveTarget;
   return{url:pathToFileURL(pick).href+(specifier.includes("?")?"?"+specifier.split("?")[1]:""),shortCircuit:true};
  }
 }
 return next(specifier,context);
}
