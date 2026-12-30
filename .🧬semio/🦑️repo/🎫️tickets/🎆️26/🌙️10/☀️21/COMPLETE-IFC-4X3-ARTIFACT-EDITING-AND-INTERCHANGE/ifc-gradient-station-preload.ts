/** 🧰 Mounts proposed gradient station authoring against exact ordinary owners. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {gradientStationUpdates} from "./ifc-gradient-station-overlay.ts";

const updates=gradientStationUpdates();
Bun.plugin({name:"ifc-gradient-station-authoring",setup(builder){
  builder.onLoad({filter:/(?:sectioned-solid|section-station-edit)[.]ts$/u},({path})=>{
    const contents=updates.get(resolve(path))??readFileSync(path,"utf8");
    return {contents,loader:"ts",resolveDir:dirname(path)};
  });
}});
