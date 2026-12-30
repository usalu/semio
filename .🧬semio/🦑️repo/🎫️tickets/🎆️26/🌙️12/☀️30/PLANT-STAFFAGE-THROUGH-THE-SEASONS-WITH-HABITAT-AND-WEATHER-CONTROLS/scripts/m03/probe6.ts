/** 🔎️ Times the steps of seasoning one stage, to see where a run is cut off. */
import { readFileSync, writeSync } from "node:fs";
const say = (text: string): void => void writeSync(2, `${(performance.now() / 1000).toFixed(1)}s ${text}\n`);
process.on("SIGTERM", () => { say(`SIGTERM received, ppid ${process.ppid}`); process.exit(143); });
say("start");
const { seasonedAsset } = await import("../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🟦️.ts");
say("season module in");
const { readPlant } = await import("../kit/🟦️.ts");
const plant = readPlant(process.argv[2]!);
say("plant read");
const season = JSON.parse(readFileSync(process.argv[3]!, "utf8")).season;
const made = seasonedAsset(plant.asset, season, { stage: process.argv[4]!, progress: 0.5, snow: 0, drought: 0, frost: 0 });
say(`seasoned ${(made.volumes["50"] as { body: unknown[] }).body.length}`);
const { default: sharp } = await import("sharp");
say(`sharp in ${typeof sharp}`);
