/** 🧮️ Memory and time of the attachment rule on one stage: loose.ts <asset> <stage> */
const { plantOf, seasonPath, detachmentIssues } = await import("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🩺️check/🟦️.ts");
const [id, stage] = process.argv.slice(2) as [string, string];
const season = JSON.parse(await Bun.file(seasonPath(id)).text()).season;
const from = performance.now();
console.log(id, stage, detachmentIssues(plantOf(id), season, [50], [stage]).length, "loose", Math.round(performance.now() - from), "ms", Math.round(process.memoryUsage().rss / 2 ** 20), "MB");
