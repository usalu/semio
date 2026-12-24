/** 👥️ Lists stale Cargo workspace memberships of one checkout or snapshot root.
 * usage: repo tools exec --light bun -- <this file> <root> */
import {cargoMembershipFindingsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";

const findings = cargoMembershipFindingsV1(process.argv[2]!);
for (const finding of findings) console.log("[membership] " + JSON.stringify(finding));
console.log("[membership] " + findings.length + " finding(s)");
