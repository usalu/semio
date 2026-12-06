/** 🧭 Checks the framework workspace membership using its actual read-only owner. */
export function assertFrameworkMembershipV1(root,port){
 const owner=port.cargoWorkspaceForManifest(root,"🧰️framework/Cargo.toml");
 port.publishSelectedCargoWorkspaceMembershipV1(root,owner,"check",[owner]);
}
