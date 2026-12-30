/** 🧰 Exercises existing IFC4.3 splice cases with the proposed station lane. */
import {dirname,resolve} from "node:path";
import {sourceEdits,stationSourceEdits} from "./ifc-section-station-source-overlay.ts";
const contents=stationSourceEdits();
Bun.plugin({name:"section-station-source-regressions",setup(builder){
  builder.onLoad({filter:/source-edits[.]ts$/u},({path})=>resolve(path)===sourceEdits?{contents,loader:"ts",resolveDir:dirname(path)}:null);
}});
