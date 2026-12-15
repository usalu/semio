import {readFileSync} from "node:fs";
import {OWNER_TREE_POLICY,publishSettledOwnerRows,readOwnerTree,settleOwnerRegistryRows} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧾️registry-consistency/🟦️.ts";
import {readBuildOwnerRegistryV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🟦️.ts";
const root="/Users/ueli/Documents/semio",settle=settleOwnerRegistryRows(readBuildOwnerRegistryV1(JSON.parse(readFileSync(root+"/📋️build-owners.json","utf8"))),readOwnerTree(root),OWNER_TREE_POLICY);
console.log(JSON.stringify({added:settle.added.map(row=>row.name),removed:settle.removed.map(row=>row.name)},null,1));
if(process.argv[2]==="publish")console.log(JSON.stringify(publishSettledOwnerRows(root,settle)));
