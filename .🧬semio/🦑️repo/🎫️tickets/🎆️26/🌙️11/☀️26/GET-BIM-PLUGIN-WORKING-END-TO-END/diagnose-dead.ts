import {readBoundDependencyGenerationsV1,readDeadDependencyGenerationsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts";
await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts");
const root=process.argv[2]!;
console.log(JSON.stringify(readDeadDependencyGenerationsV1(root,readBoundDependencyGenerationsV1(root)!),null,1));
