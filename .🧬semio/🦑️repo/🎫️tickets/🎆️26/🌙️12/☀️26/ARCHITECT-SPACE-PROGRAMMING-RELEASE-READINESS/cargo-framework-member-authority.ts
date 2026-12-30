import { resolve, dirname } from "node:path";
import { cargoDeclaredPackageSelectionsV1, cargoWorkspaceForManifest, cargoWorkspaceMembers } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
const root=resolve(".");
const pairs=[
["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔲️WindowFrame/📦️packages/🦀️rust/Cargo.toml","semio-ui-window-frame"],
["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/📦️packages/🦀️rust/Cargo.toml","semio-renderer-wgpu-raster-decode"],
["🧰️framework/🔨️modules/🔲️pixels/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml","semio-framework-pixels-tests"],
["🧰️framework/🔨️modules/🔲️pixels/🧪️tests/🥣️kernel/📦️packages/🦀️rust/Cargo.toml","semio-framework-pixels-kernel-laws"],
];
let failed=false;
for(const [manifest,name] of pairs){const owner=cargoWorkspaceForManifest(root,manifest);const selected=cargoDeclaredPackageSelectionsV1(root,manifest,[name]);const inventory=cargoWorkspaceMembers(root,owner,undefined,dirname(manifest));const valid=owner.directory==="🧰️framework"&&selected?.length===1&&selected[0].manifest===manifest&&inventory.some(row=>row.manifest===manifest&&row.name===name);console.log(JSON.stringify({name,workspace:owner.directory,selected:selected?.length??0,included:inventory.some(row=>row.manifest===manifest&&row.name===name),valid}));failed ||= !valid;}
if(failed)process.exit(1);
