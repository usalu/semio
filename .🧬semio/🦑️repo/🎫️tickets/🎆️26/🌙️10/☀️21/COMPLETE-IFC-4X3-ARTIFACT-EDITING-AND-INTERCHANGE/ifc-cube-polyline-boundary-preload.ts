/** 🧰 Mounts only the guarded cube polyline candidate for owner verification. */
import {plugin} from "bun";
import {dirname} from "node:path";
import {cubeBoundaryUpdates} from "./ifc-cube-polyline-boundary-overlay.ts";
const {updates}=cubeBoundaryUpdates();
plugin({name:"cube-boundary-owner",setup(builder){
  builder.onLoad({filter:/(?:advanced-boundary|geometry|app)[.]ts$/u},({path})=>{
    const contents=updates.get(path);
    return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};
  });
}});
