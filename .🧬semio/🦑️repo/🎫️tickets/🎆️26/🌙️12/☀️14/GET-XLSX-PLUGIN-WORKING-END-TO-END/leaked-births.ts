/** 🥚️ Runs the repo's own leaked-birth sweep on this checkout; prints its verdicts, and removes only with `--write`. */
import {join} from "node:path";
const root=process.cwd(),sweep=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🥚️leaked-births/🟦️.ts"));
console.log(sweep.readLeakedBirthCandidatesV1(root));
console.log(await sweep.sweepLeakedBirthsV1(root,sweep.realLeakedBirthPortsV1(),{dryRun:!process.argv.includes("--write"),language:"en"}));
