import {landBuildOverlayV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts";
import {landChangesetV1,readLandPolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const limits=readLandPolicyV1(),changeset=landChangesetV1(process.argv[2]!,limits);
await landBuildOverlayV1("/Users/ueli/Documents/semio",process.argv[3]!,changeset,{notice:line=>console.error(line)},limits);
console.log("built",changeset.entries.length);
