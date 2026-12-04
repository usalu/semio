import {existsSync} from "node:fs";
import {landChangesetV1,landOverlayBaseV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {landBuildOverlayV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";
const root="/Users/ueli/Documents/semio",stages=process.argv.slice(2);
const overlay=landOverlayBaseV1(root)+"/boot-RS13";
console.log(overlay,existsSync(overlay));
for(const s of stages){await landBuildOverlayV1(root,overlay,landChangesetV1(s));console.log("built",s);}
