import {readAttestationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
for(const s of ["/Users/Shared/semio-store"]){const a=await readAttestationV1(s,"g1-server",new AbortController().signal);console.log(s,!!a,a&&Object.keys(a.cursors).length);}
