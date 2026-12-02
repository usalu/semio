/** 🏃️ The gaits of the looping clips as the volleyball clip contract derives them from the asset (drift of the standing feet): velocity ahead and to the left, speed and stride per cycle. repo tools exec bun -- gaits.ts <asset.json> */
import { deriveClips } from "../../../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/📋️clips/🧮️derive/🟦️.ts";
const a = (await Bun.file(process.argv[2]!).json()).asset;
const clips: any = deriveClips(a, 60);
console.log("| clip | cycle s | ahead m/s | left m/s | speed m/s | stride m |\n|---|---|---|---|---|---|");
for (const [id, c] of Object.entries(clips) as any) if (c.loop) console.log(`| \`${id}\` | ${c.durationS} | ${c.gait?.forwardMS ?? "–"} | ${c.gait?.leftMS ?? "–"} | ${c.gait?.speedMS ?? "–"} | ${c.gait?.strideM ?? "–"} |`);
