/** 🕳️ One-shot fleet repair of the blind puts of g1-m04 (2026-12-18 16:20Z): runs the restore round of the coordinator over the whole journal of the origin with the blind regression verdict. Usage: bun blind-repair.mjs [--apply] */
import {heldRestoreRoundV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/↩️restore/🟨️.mjs";
import {heldRestoreJournalV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/↩️restore/🟨️.mjs";
import {heldReleasePolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/🟨️.mjs";
const apply=process.argv.includes("--apply");
const policy={...heldReleasePolicyV1,republishFirstSegments:100,maximumBlindChecks:100000,maximumRepublishes:5000,maximumRepublishPending:5000,deadlineMilliseconds:900000,maximumJournalBytes:1<<28,restoreStateFile:".cache/f/held-restore-blind-oneshot.json"};
const round=await heldRestoreRoundV1({worktree:"/Users/ueli/Documents/semio",storeRoot:"/Users/Shared/semio-store",self:"g1-server",policy,dryRun:!apply,journal:(store,cursors,now,pol)=>{const r=heldRestoreJournalV1(store,cursors,now,pol);return {...r,events:r.events.filter(e=>e.origin==="g1-m04"&&e.blind===true)};},nowMs:Date.now(),audit:()=>{}});
const {rows,planned,...rest}=round;console.log(JSON.stringify(rest));
console.log(rows.slice(0,15).map(r=>r.detail.path).join("\n"));
