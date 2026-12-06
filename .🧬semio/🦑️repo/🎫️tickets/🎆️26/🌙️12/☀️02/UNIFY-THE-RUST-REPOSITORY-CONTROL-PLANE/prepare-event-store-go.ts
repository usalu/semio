import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { canonicalGoPlan } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🐹️go-plan/🟦️.ts";

const [workspace, scratch] = process.argv.slice(2);
const source = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📡️events/📦️packages/🐹️go");
const projected = canonicalGoPlan(source);
const replace = projected.sourceReplacements;
for (const name of ["🗄️store", "🐚️unix-host", "🪟️windows-host"]) {
  const exact = join(source, ...name === "🗄️store" ? [name, "🐹️.go"] : ["🗄️store", name, "🐹️.go"]);
  if (!Object.values(replace).includes(exact)) throw Error(`canonical Go plan omitted ${exact}`);
}
mkdirSync(scratch, { recursive: true });
writeFileSync(join(scratch, "go.mod"), `module semio.tech/ticket/event-store-actor

go 1.25

require github.com/usalu/semio/repo/events v0.0.0

replace github.com/usalu/semio/repo/events => ${JSON.stringify(source)}
`);
writeFileSync(join(scratch, "overlay.json"), JSON.stringify({Replace: replace}));
console.log(JSON.stringify({sources: Object.keys(replace).length, packages: projected.packages}));
