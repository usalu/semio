import {readDependencyPointersV1,readBoundDependencyGenerationsV1,readHeldDependencyGenerationsV1,planDependencyGenerationCollectionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts";
const root=process.argv[2]!;
console.log(JSON.stringify({pointers:readDependencyPointersV1(root),bound:readBoundDependencyGenerationsV1(root),held:readHeldDependencyGenerationsV1(root,undefined,true),plan:planDependencyGenerationCollectionV1(root,{readOnly:true})},null,1));
