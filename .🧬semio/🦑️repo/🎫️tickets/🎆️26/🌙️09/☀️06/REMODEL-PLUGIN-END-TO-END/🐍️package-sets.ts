/** ♻️ Shows (`plan`) or removes (`collect`) the retired JavaScript package sets through their owner's collector. Usage: bun <this file> plan|collect */
import {collectDependencyGenerationsV1, inspectDependencyGenerationCollectionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts";
const store = "/Volumes/SemioBuild/state/b/d/m";
console.log(JSON.stringify(inspectDependencyGenerationCollectionV1(store), null, 1));
if (process.argv[2] === "collect") console.log(JSON.stringify(await collectDependencyGenerationsV1(store, {dryRun: false}), null, 1));
