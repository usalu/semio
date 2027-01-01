/** 🔬 Binds the pending revision-local native STEP source helper to its tests. */
import {plugin} from "bun";
import {previewReadUpdates} from "./ifc-r403-preview-read-once.ts";
const {delta}=await previewReadUpdates();
plugin({name:"IFC revision-local source reads",setup(build){
 build.onLoad({filter:/[/\\](?:texture|source-edits)[.]ts$/u},args=>{
  const contents=delta.get(args.path);
  if(contents)return {contents,loader:"ts"};
 });
}});
