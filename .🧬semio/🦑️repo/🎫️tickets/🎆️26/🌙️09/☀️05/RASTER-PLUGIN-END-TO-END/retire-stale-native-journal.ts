/** 🧯️ Retires the obsolete pre-sibling Native storage generation through the module's own stale plan and retirement. */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {planStaleNativeStorageRetirementV1,retireStaleNativeStorageV1,systemNativeStorageStalePortV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🩹️stale/🟦️.ts";
const root=process.argv[2]!,journal=join(root,"storage-events.jsonl"),plan=planStaleNativeStorageRetirementV1(root,readFileSync(journal,"utf8"));
if(!plan)throw Error("Journal is not a recognised stale generation");
console.log(JSON.stringify(plan));
if(process.argv[3]==="--retire"){await retireStaleNativeStorageV1(root,journal,plan,systemNativeStorageStalePortV1);console.log("retired");}
