/** 🔖️Stages the channel version bump: bun stage-channel-bump.ts <workspace root> <pin> <stage folder> — writes every file the bump changes below the stage folder, touches nothing else, and prints what the census still finds. */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { channelVersionCensus, writeChannelVersionConsumers, CHANNEL_VERSION_PIN_PATH } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/🔍️census/🟦️.ts";
import { loadChannelVersionSourceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/🟦️.ts";

const [root, wanted, stage] = process.argv.slice(2) as [string, string, string];
const pin = Number(wanted);
const loaded = loadChannelVersionSourceV1(root);
const staged = new Map<string, string>();
const source = { ...loaded, pin, readText: (path: string) => staged.get(path) ?? loaded.readText(path) };
const { written, refused } = writeChannelVersionConsumers(source, { guest: true, writeText: (path, text) => { staged.set(path, text); } });
const pinText = loaded.readText(CHANNEL_VERSION_PIN_PATH).replace(/("channelVersion":\s*)\d+/, `$1${pin}`);
staged.set(CHANNEL_VERSION_PIN_PATH, pinText);
for (const [path, text] of staged) { const target = join(stage, path); mkdirSync(dirname(target), { recursive: true }); writeFileSync(target, text); }
console.log(`pin ${loaded.pin} -> ${pin}: ${written.length} consumers written, ${refused.length} refused, ${loaded.consumers.length} registered`);
for (const path of written) console.log("written", path);
for (const line of refused) console.log("refused", line);
for (const finding of channelVersionCensus(source).findings) console.log("finding", finding.problem, finding.path, finding.detail);
