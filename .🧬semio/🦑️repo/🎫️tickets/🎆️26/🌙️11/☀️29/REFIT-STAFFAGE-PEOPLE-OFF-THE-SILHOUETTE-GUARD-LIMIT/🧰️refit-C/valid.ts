/** ✅️ `validateAsset` of one person alone: valid.ts <id|file.json> prints the number of issues and each issue (code, path, English message), the light check a trial copy must pass before anything heavier runs, because the site release build throws on any issue.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts — `validateAsset` */
import { join } from "node:path";
import { S, readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

const { validateAsset } = await import(join(S, "🔨️modules", "🗂️catalog", "🟦️.ts"));
const issues = validateAsset(readDoc(process.argv[2]!).doc.asset) as { code: string; path: string; message: { en: string } }[];
console.log(`validate: ${issues.length} issues`);
for (const issue of issues) console.log(`   ${issue.code} ${issue.path}: ${issue.message.en}`.slice(0, 400));
