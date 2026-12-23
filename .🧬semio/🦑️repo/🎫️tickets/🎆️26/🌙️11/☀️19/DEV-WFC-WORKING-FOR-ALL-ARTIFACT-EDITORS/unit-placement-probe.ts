/** 🔭️ Reads whether the registered compiler image resolves, so a release build takes it and never opens the Rust partition below .cache/b/r. */
import {repositoryCommittedDarwinCompilerLaneV1,repositoryFundedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts";
const placement=repositoryFundedDarwinCompilerPlacementV1("/Users/ueli/Documents/semio");
console.log(JSON.stringify({child:placement.child.directory,root:placement.root,committed:repositoryCommittedDarwinCompilerLaneV1(placement),present:repositoryFundedDarwinCompilerPresentV1(placement)}));
