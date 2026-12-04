import {existsSync} from "node:fs";
import {landChangesetV1,landOverlayBaseV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {landBuildOverlayV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";
const root="/Users/ueli/Documents/semio",stage="/Users/ueli/semio-wave-sp/1203/C2/stage";
const overlay=landOverlayBaseV1(root)+"/boot-C2";
console.log(overlay,existsSync(overlay));
await landBuildOverlayV1(root,overlay,landChangesetV1(stage));
console.log("built");
