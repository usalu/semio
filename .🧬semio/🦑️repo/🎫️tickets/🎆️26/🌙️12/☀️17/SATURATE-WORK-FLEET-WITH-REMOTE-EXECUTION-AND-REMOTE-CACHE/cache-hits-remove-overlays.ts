/** 🧹️ Removes the named scratch overlay folders through the land tool: repo <this file> <overlay-directory>... */
import { landRemoveOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";

for (const overlay of process.argv.slice(2)) console.log(overlay, (await landRemoveOverlayV1(overlay)) ?? "removed");
