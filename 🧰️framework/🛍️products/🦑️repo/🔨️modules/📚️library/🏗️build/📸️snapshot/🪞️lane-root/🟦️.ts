import {basename,dirname,join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};

const receiptSuffix=".receipt.json";

/** 🪞️ The root of the snapshot lane a command runs in, read from the environment its snapshot door bound (`<base>/<lane>.receipt.json` names `<base>/<lane>`), or `undefined` for a command that runs on the live checkout.
 * @see ../🟦️.ts `snapshotRunV1` */
export function snapshotLaneRootOfV1(environment:Readonly<Record<string,string|undefined>>):string|undefined{
 const names=policy.environment,receipt=environment[names.receipt];
 if(environment[names.marker]===undefined||receipt===undefined||!basename(receipt).endsWith(receiptSuffix)||basename(receipt)===receiptSuffix)return undefined;
 return join(dirname(receipt),basename(receipt).slice(0,-receiptSuffix.length));
}
