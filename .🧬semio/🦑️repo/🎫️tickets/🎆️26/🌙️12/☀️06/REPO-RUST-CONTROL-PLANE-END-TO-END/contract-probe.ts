import { isBlockingBreach } from "@semio-tech/repo-lib/policy";
import { discoverTestCases, loadOracleRegistry, repoRootFromHere, caseContractBreaches } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📦️packages/🟦️typescript/🟦️.ts";

const root = repoRootFromHere();
const registry = loadOracleRegistry(root);
const cases = discoverTestCases(root);
const filter = process.argv[2] ?? "";
const selected = filter === "" ? cases : cases.filter((entry) => entry.caseDir.includes(filter));
const breaches = caseContractBreaches(root, selected, registry).filter(isBlockingBreach);
for (const breach of breaches) console.log(`${breach.kind}\t${breach.scope}\t${breach.summary}`);
console.log(`cases=${selected.length} blocking=${breaches.length}`);
