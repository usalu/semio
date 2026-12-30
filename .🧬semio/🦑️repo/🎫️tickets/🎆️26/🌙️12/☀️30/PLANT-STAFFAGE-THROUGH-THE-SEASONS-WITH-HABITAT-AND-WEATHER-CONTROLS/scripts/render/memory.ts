/** 🧮️ Where the memory of one season check goes: resident size after each step. */
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const mb = (label: string): void => console.log(label.padEnd(26), Math.round(process.memoryUsage().rss / 2 ** 20), "MB", Math.round(performance.now()), "ms");
mb("start");
const check = await import(`${S}/🔨️modules/🍂️season/🩺️check/🟦️.ts`); mb("check module");
const { seasonedAsset } = await import(`${S}/🔨️modules/🍂️season/🟦️.ts`);
const { evaluate } = await import(`${S}/🔨️modules/🧮️evaluation/🟦️.ts`);
const { depict, defaultDepictionOptions } = await import(`${S}/🔨️modules/🎨️depiction/🟦️.ts`); mb("modules");
const id = process.argv[2]!;
const asset = check.plantOf(id); mb("asset");
const season = JSON.parse(await Bun.file(check.seasonPath(id)).text()).season; mb("season");
const validate = check.seasonValidator(); mb("validator");
validate({ version: "semio.staffage-season/v1", season }); mb("validated");
check.seasonIssues(asset, season, check.calendarOf(id)); mb("issues");
for (const { stage } of season.stages.slice(0, 3)) {
  const made = seasonedAsset(asset, season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 }); mb(`transform ${stage}`);
  const selector = { kind: "scale", scale: { denominator: 50 } } as const;
  const state = evaluate(made, { kind: "pose", pose: made.presentation.defaultPose }, selector); mb("  evaluate");
  depict(state, { ...defaultDepictionOptions("realistic", "light-solid", "en", 50, "elevation"), representation: selector }); mb("  depict");
  Bun.gc(true); mb("  collected");
}
