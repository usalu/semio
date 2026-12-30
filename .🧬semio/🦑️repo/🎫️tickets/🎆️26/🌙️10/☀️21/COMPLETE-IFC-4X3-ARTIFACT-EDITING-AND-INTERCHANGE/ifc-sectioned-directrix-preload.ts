/** 🔍 Exercises the proposed section path through the ordinary IFC geometry entry. */
import {dirname,resolve} from "node:path";
import {directrixUpdates} from "./ifc-sectioned-directrix-overlay.ts";
const sources=directrixUpdates();
Bun.plugin({name:"sectioned-directrix-validation",setup(builder){
  builder.onResolve({filter:/planar-collinearity[.]ts$/u},({path,importer})=>{
    const target=resolve(dirname(importer),path);
    if(sources.has(target))return {path:target};
  });
  builder.onLoad({filter:/(?:sectioned-solid|grid-placement|planar-collinearity)[.]ts$/u},({path})=>{
    const contents=sources.get(resolve(path));
    if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)};
  });
}});
