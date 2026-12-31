/** 🧹️ Retires only the known interrupted ventilation stage overlay under its original writer lock. */
import {existsSync,lstatSync,readFileSync} from "node:fs";
import {resolve} from "node:path";
import {stageOverlayLockV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧹️retention/🟦️.ts";
import {landRemoveOverlayV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";
const root="/Users/ueli/Documents/semio",overlay="/Users/ueli/.l/3f08/st-ventilation-io-473bd2";
const run=JSON.parse(readFileSync(root+"/.cache/f/runs/20261230T165240709Z-11023-83th65/run.json","utf8"));
if(run.state!=="cancelled"||run.exitCode!==130||!run.command.includes("ventilation-io"))throw Error("Expected cancelled original stage run");
const release=stageOverlayLockV1(overlay);
try {if(existsSync(overlay)){if(!lstatSync(overlay).isDirectory())throw Error("Expected owned overlay directory");const failure=await landRemoveOverlayV1(overlay);if(failure)throw Error("Overlay removal failed: "+failure);}console.log("Retired the cancelled ventilation overlay");} finally {release();}
