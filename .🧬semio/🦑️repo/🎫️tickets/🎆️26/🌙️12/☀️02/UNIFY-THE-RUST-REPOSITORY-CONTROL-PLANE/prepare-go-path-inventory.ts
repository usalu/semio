import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { canonicalGoPlan } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🐹️go-plan/🟦️.ts";

const [workspace, scratch] = process.argv.slice(2);
const source = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🏠️workspace/📦️packages/🐹️go");
const sandbox = join(source, "🏖️sandbox");
const files = {...canonicalGoPlan(source).sourceReplacements, ...canonicalGoPlan(sandbox).sourceReplacements};
mkdirSync(scratch, {recursive:true});
writeFileSync(join(scratch,"go.mod"), `module semio.tech/ticket/inventory

go 1.25

require github.com/usalu/semio/repo/workspace v0.0.0
require github.com/usalu/semio/repo/workspace/sandbox v0.0.0
replace github.com/usalu/semio/repo/workspace => ${JSON.stringify(source)}
replace github.com/usalu/semio/repo/workspace/sandbox => ${JSON.stringify(sandbox)}
`);
writeFileSync(join(scratch,"overlay.json"), JSON.stringify({Replace:files}));
