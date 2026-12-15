/** 🧮️ Prints each declared cache partition's artifact charge beside its persisted receipt. */
import {repositoryCacheBudgetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
const budget=repositoryCacheBudgetV1(process.cwd());
for(const[id,row]of Object.entries(budget.partitions))console.log(id,(row as {maximumArtifactBytes:number}).maximumArtifactBytes);
