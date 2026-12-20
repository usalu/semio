/** 🧷️ Lock hold: while the live pair of package manifests and root lock disagrees, the stage that installs the dependencies keeps the digest it last passed for, for a bounded time. Pure functions over the declared policy.
 * @see ./🧬️schema/🔣️.json
 * @see ./🐍️.py */
import {existsSync} from "node:fs";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {javascriptStaleLockTextsV1} from "../../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";

export const READY_LOCK_HOLD_POLICY_V1=schema.definitions.Policy.const;
const policy=READY_LOCK_HOLD_POLICY_V1;

/** 🧾️ The state of the hold after one look: when the pair first disagreed (`null` while it agrees) and whether the last good digest is kept. */
export type ReadyLockHoldV1=Readonly<{since:number|null;hold:boolean}>;

/** 🧷️ The hold after a look at the pair: it starts at the first incoherent look, is kept until `holdMaximumMilliseconds` have passed since then and ends at once when the pair agrees. A pure function.
 * @see ./🐍️.py the independent reading
 * @see ./🧪️vectors.json the shared vectors */
export function readyLockHoldV1(input:Readonly<{coherent:boolean;now:number;since:number|null}>):ReadyLockHoldV1{
 if(input.coherent)return Object.freeze({since:null,hold:false});
 const since=input.since??input.now;
 return Object.freeze({since,hold:input.now-since<policy.holdMaximumMilliseconds});
}

/** #️⃣ The digest a dependency stage counts for: the one it last passed for while the hold keeps it and a pass is recorded, else the live one. A pure function.
 * @see ./🐍️.py the independent reading
 * @see ./🧪️vectors.json the shared vectors */
export const readyLockHeldDigestV1=(input:Readonly<{hold:boolean;live:string;passed:string|null}>):string=>input.hold&&input.passed!==null?input.passed:input.live;

/** 📣️ The transition a look made, `null` when nothing changed: `held` at the start, `released` when the pair agrees again, `expired` when the bound ended the hold. A pure function.
 * @see ./🐍️.py the independent reading */
export function readyLockHoldTransitionV1(before:ReadyLockHoldV1,after:ReadyLockHoldV1):"held"|"released"|"expired"|null{
 if(before.since===null&&after.since!==null&&after.hold)return"held";
 if(before.since!==null&&after.since===null)return"released";
 if(before.hold&&!after.hold)return"expired";
 return null;
}

/** 🗣️ The line of a transition in English and German. */
export const readyLockHoldTextV1=(transition:"held"|"released"|"expired",stage:string):string=>(["en","de"] as const).map(language=>policy.texts[transition][language].replaceAll("{stage}",stage).replaceAll("{minutes}",String(Math.round(policy.holdMaximumMilliseconds/60000)))).join(" / ");

/** 🩺️ Whether the live pair of package manifests and lock files of the checkout `root` agrees by the repo's own frozen-lock comparison; a pair that cannot be read (a file being written) disagrees, a checkout without a root manifest has nothing to disagree.
 * @see ../../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts */
export function readyLockCoherentV1(root:string):boolean{
 if(!existsSync(join(root,"package.json")))return true;
 try{return javascriptStaleLockTextsV1(root,["en"]).length===0;}catch{return false;}
}
