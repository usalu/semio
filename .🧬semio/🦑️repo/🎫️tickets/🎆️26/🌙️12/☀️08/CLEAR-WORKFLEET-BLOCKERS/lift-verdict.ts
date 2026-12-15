/** 🔎️ Prints the product lift verdict (tiers `liftVerdictV1`) for the evidence on stdin, with the en and de text of its reason. */
import {LIFT_REASON_TEXTS_V1,liftVerdictV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts";
const input=JSON.parse(await Bun.stdin.text()),verdict=liftVerdictV1(input.attestation,input.head,input.nowMs);
console.log(JSON.stringify({...verdict,text:LIFT_REASON_TEXTS_V1[verdict.reason]}));
