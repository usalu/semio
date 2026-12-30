import {resolve} from "node:path";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const directory = resolve(import.meta.dirname, "🗑️generated/ventilation");
for (const root of [resolve("."), "/Users/ueli/.l/3f08/c/e4eedb829d55"]) {
  const stage = readPatchStageV1(root, directory, readLandPolicyV1());
  stage.verify();
  console.log(root, stage.digest, stage.changeset.entries.length);
}
