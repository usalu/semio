import {resolve} from "node:path";
import {codeDigestV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
import {publishCodeSnapshotV1,sealCodeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🟦️.ts";

/** 📤️ Seals the live replica module of this worktree without pruning other seals and publishes it to the store, the delivery step of `m08-m12-m16-m17-readiness.md`. */
const root=resolve(import.meta.dir,"../../../../../../.."),moduleRoot=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"),store="/Users/Shared/semio-store";
const digest=await codeDigestV1(moduleRoot);
const sealed=await sealCodeV1({root,moduleRoot,digest,digestOf:codeDigestV1,keep:99});
console.log(JSON.stringify({digest,sealed}));
if(sealed.reason===null)console.log(JSON.stringify(await publishCodeSnapshotV1({root,store,digest,originId:"g1-server"})));
