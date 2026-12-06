/** 🔍 Finds physical same-repository compiler records whose floor exceeds the authored prior. */
import {existsSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [owner,store]=process.argv.slice(2);
const policy=await import(pathToFileURL(owner).href) as typeof import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts");
const root=join(store,"components");
const paths=[policy.unitHistoryPathV1(root),policy.localUnitHistoryPathV1(root)];
const histories=await Promise.all(paths.filter(existsSync).map(file=>policy.readUnitHistoryV1(file)));
const names=new Set<string>();
for(const history of histories)for(const key of history.keys()){
 const row=policy.unitKeyPartsV1(key);
 if(row)names.add(row.crate+"|"+row.target);
}
const rows=[];
for(const name of names){
 const [crate,target]=name.split("|");
 const unit={crate:crate!,target:target!,final:false};
 const learned=Math.max(0,...histories.map(history=>policy.unitLearnedPeakMegabytesV1(history,unit)??0));
 const baseline=policy.unitGrantMegabytesV1(policy.UNIT_CEILING_POLICY_V1,unit);
 const grant=policy.unitGrantMegabytesV1(policy.UNIT_CEILING_POLICY_V1,unit,learned);
 if(grant>baseline)rows.push({unit:name+"|library",learned,baseline,grant});
}
console.log(JSON.stringify(rows.sort((a,b)=>a.grant-b.grant).slice(0,20)));
