/** ⏱️ CPU seconds of the attachment rule of one season file: `<bun> attach-time.ts <asset>`. */
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { detachmentIssues, plantOf, seasonPath } = await import(`${S}/🔨️modules/🍂️season/🩺️check/🟦️.ts`);
const { readFileSync } = await import("node:fs");
const id = process.argv[2]!;
const asset = plantOf(id);
const season = JSON.parse(readFileSync(seasonPath(id), "utf8")).season;
for (const d of [500, 200, 100, 50]) {
  const [from, cpu] = [performance.now(), process.cpuUsage()];
  const issues = detachmentIssues(asset, season, [d]);
  const used = process.cpuUsage(cpu);
  console.log(`${id} 1:${d} wall ${((performance.now() - from) / 1000).toFixed(1)} s, cpu ${((used.user + used.system) / 1e6).toFixed(1)} s, ${issues.length} issues`);
}
