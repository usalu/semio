import { languageLawFindingsV1, readLanguageLawSourcesV1, proseSitesV1, type LanguageLawAllowlistV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🗣️language-catalogs/🟦️.ts";
import allowlist from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🗣️language-catalogs/🔒️allowlist/🔣️.json" with { type: "json" };
const ws = process.cwd();
const f = languageLawFindingsV1(readLanguageLawSourcesV1(ws), allowlist as LanguageLawAllowlistV1);
console.log(JSON.stringify(f));
