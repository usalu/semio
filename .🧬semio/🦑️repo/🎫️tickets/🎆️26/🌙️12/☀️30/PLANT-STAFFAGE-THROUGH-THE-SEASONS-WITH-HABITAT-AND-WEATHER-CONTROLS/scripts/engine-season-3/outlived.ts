/** 🫥️ outlived.ts <asset…> [--root <staffage>]: the rendition rule over every stage of each plant. */
import { readFileSync } from "node:fs";
const args = process.argv.slice(2);
const at = args.indexOf("--root");
const S = at < 0 ? "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage" : args.splice(at, 2)[1]!;
const { plantOf, seasonPath, outlivedIssues } = await import(`${S}/🔨️modules/🍂️season/🩺️check/🟦️.ts`);
for (const id of args) {
  const issues: string[] = outlivedIssues(plantOf(id), JSON.parse(readFileSync(seasonPath(id), "utf8")).season);
  console.log(`${id}: ${issues.length} outlived`);
  for (const issue of issues.slice(0, 6)) console.log(`  ${issue.slice(0, 220)}`);
  (globalThis as any).Bun?.gc(true);
}
