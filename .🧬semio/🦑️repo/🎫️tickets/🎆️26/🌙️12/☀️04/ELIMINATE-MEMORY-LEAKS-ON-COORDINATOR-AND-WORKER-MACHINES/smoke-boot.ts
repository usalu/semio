/** 💨️ Times one `smokeBootV1` of the live replica code (first attestation of a throw-away daemon) to tell a slow host from a daemon that cannot boot. */
import {smokeBootV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts";
const started=performance.now(),failure=await smokeBootV1(undefined,Number(process.argv[2]??300000));
console.log(JSON.stringify({failure,ms:Math.round(performance.now()-started)}));
process.exit(0);
