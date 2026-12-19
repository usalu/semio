/** 🩺️ Runs the publish verb's artifact check on a built directory. Usage: bun site-check.ts <dist> */
import { releaseProctorOrigin, siteArtifactProblems } from "../../../../../../../../🎓️teaching/🏛️architecture/📚️course/🚀️deploy/🌐️site/🟦️.ts";
const problems = siteArtifactProblems(process.argv[2]!, releaseProctorOrigin());
console.log(problems.length ? `problems:\n- ${problems.join("\n- ")}` : "no problems");
