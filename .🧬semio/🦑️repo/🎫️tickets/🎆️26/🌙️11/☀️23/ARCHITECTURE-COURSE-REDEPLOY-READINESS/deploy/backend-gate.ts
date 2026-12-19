/** 🧭️ The deploy-check steps that need no Docker: drift from `🚀️deploy/🔣️.json` and the legal links of a public release. */
import { courseLegalProblems, deploymentDrift } from "../../../../../../../../🎓️teaching/🏛️architecture/📚️course/🚀️deploy/🟦️.ts";

const root = process.argv[2]!;
const drift = deploymentDrift(root), legal = courseLegalProblems();
console.log(JSON.stringify({ drift, legal }, null, 1));
process.exit(drift.length > 0 ? 1 : 0);
