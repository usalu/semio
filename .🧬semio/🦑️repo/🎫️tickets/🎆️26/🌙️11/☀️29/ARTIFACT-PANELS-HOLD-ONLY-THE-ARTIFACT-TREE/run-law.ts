import { policyArtifactPanelTreeBreaches } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧩️plugin-consistency/🌳️artifact-tree/🟦️.ts";
for (const b of policyArtifactPanelTreeBreaches(process.cwd())) console.log(`${b.scope.replace(/.*\/✏️s\/🔌️plugins\//, "").replace(/🏅️standards\/🔖️1\/🪆️subsets\/[^/]*\/✏️editor\//, "")}:${b.line} ${b.id.split("-").pop()}`);
