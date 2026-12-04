/** 🥾 Exercises existing React entry requests through the scoped Original planner. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const birth = resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth");
const { rootDevPlaygroundFreshCapabilitiesV1 } = await import(pathToFileURL(resolve(birth, "🟦️.ts")).href);
const fixtures = JSON.parse(readFileSync(resolve(birth, "🧫️fixtures/playground.json"), "utf8")) as { argv: string[]; profile: string | null }[];
const selected = fixtures.filter(row => row.argv[3] === "react" && row.profile);
if (selected.length !== 2) throw Error("The authored React fixture scope changed");
for (const { argv, profile } of selected) {
  const result = await rootDevPlaygroundFreshCapabilitiesV1(workspace, argv, {});
  const original = ["repo", ...argv];
  if (result?.buildMode !== profile || JSON.stringify(result.launches[0]) !== JSON.stringify(original)) throw Error(argv.join(" "));
  const prerequisites = result.launches.slice(1);
  if (argv[2] === "play-raster" && prerequisites.length !== 0) throw Error("An undeclared variant cannot authorize generators");
  console.log(JSON.stringify({ variant: argv[2], profile, prerequisites }));
}
