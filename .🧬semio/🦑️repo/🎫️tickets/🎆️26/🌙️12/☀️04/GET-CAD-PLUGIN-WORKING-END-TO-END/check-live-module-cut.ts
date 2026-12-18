import { moduleFilesOfCutV1, unresolvedImportsOfCutV1, missingCargoMembersOfCutV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧱️module-cut/🟦️.ts";
const root = Bun.argv[2] ?? process.cwd();
const files = moduleFilesOfCutV1(root);
const gaps = unresolvedImportsOfCutV1(root, files);
const missingCargoMembers = missingCargoMembersOfCutV1(root);
console.log(JSON.stringify({root,files:files.length,gaps:gaps.slice(0,12),missingCargoMembers:missingCargoMembers.slice(0,12)}));
if (gaps.length > 0 || missingCargoMembers.length > 0) process.exitCode = 1;
