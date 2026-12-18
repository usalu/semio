import schema from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json" with {type:"json"};
import {emergencyPortsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs";
import {reclaimPortsV1,reclaimOverlayVolumeV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🟨️.mjs";
const policy=(schema as any).definitions.Policy.const.disk.emergency,dry=process.argv[2]!=="run";
const ports=reclaimPortsV1(emergencyPortsV1(policy,()=>null),policy);
console.log(JSON.stringify(reclaimOverlayVolumeV1({policy,platform:process.platform,home:process.env.HOME,dryRun:dry,deadline:Date.now()+600000,cancelled:()=>false},ports),null,1));
