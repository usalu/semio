import {meshPolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import {emergencyPortsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs";
import {reclaimOverlayVolumeV1,reclaimPortsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🟨️.mjs";
const home=process.argv[2],policy=meshPolicyV1.disk.emergency,base=emergencyPortsV1(policy,()=>0),ports=reclaimPortsV1(base,policy);
const rows=[];const done=reclaimOverlayVolumeV1({policy,home,worktree:home,platform:"darwin",floorBytes:1,targetBytes:2,nowMs:Date.now(),deadline:Date.now()+60000},ports,row=>rows.push(row));
console.log(JSON.stringify({done,rows},null,1));
