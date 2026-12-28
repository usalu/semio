import {discoverCargoWorkspaces,cargoMembershipFindingsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
const root=process.cwd(),owners=discoverCargoWorkspaces(root),hub=owners.find(row=>row.directory==='🌎️hub');
if(!hub)throw new Error('Hub workspace missing from admitted inventory');
console.log(JSON.stringify({manifest:hub.manifest,findings:cargoMembershipFindingsV1(root,owners,hub)}));
