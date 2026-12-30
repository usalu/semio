/** 🧰 Mounts the proposed native indexed swept path in ordinary geometry tests. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {sweptIndexedUpdates} from "./ifc-swept-indexed-overlay.ts";
const sources=sweptIndexedUpdates();
if(sources.size)Bun.plugin({name:"ifc-indexed-swept-disk",setup(builder){
  builder.onResolve({filter:/(?:swept-indexed|circular-arc)[.]ts$/u},({path,importer})=>{
    const linked=resolve(dirname(importer),path);
    if(sources.has(linked))return {path:linked};
  });
  builder.onLoad({filter:/(?:geometry|csg|type-preview|swept-indexed|open-indexed-curve|circular-arc)[.]ts$/u},({path})=>{
    const contents=sources.get(resolve(path));
    return {contents:contents??readFileSync(path,"utf8"),loader:"ts",resolveDir:dirname(path)};
  });
}});
