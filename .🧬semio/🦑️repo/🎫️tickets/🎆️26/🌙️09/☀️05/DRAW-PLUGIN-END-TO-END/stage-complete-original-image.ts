/** 🧩 Composes the authenticated original-image candidate without touching live sources. */
import { applyPatch, createTwoFilesPatch, parsePatch } from "diff";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
const ticket=dirname(import.meta.path);
const patches=["original-media-metadata-candidate.patch","raster-samples-candidate.patch","image-publication-candidate.patch","image-reserved-integration-candidate.patch","image-picker-isolated-factory-candidate.patch","image-root-picker-candidate.patch","image-picker-work-guards-candidate.patch","image-host-owner-candidate.patch"];
const originals=new Map<string,string>(), values=new Map<string,string>();
for(const name of patches){
 for(const row of parsePatch(readFileSync(join(ticket,name),"utf8"))){
  const path=(row.newFileName??"").replace(/^b\//,"");
  if(!path || path==="/dev/null")throw Error(`${name}: unsupported removal ${path}`);
  const before=values.has(path)?values.get(path)!:existsSync(path)?readFileSync(path,"utf8"):"";
  if(!originals.has(path))originals.set(path,before);
  const after=applyPatch(before,row);
  if(after===false)throw Error(`${name}: failed to compose ${path}`);
  values.set(path,after);
 }
}
let output="";
for(const [path,value] of values){const before=originals.get(path)!;if(before!==value)output+=createTwoFilesPatch(existsSync(path)?`a/${path}`:"/dev/null",`b/${path}`,before,value,"","");}
writeFileSync(join(ticket,"image-original-complete-candidate.patch"),output);
console.log(`composed ${patches.length} patches across ${values.size} files`);
