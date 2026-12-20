import {createHash, randomInt} from "node:crypto";
import {createReadStream} from "node:fs";
import {mkdir, readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {createInterface} from "node:readline";
import {lostKeepV1, lostLocationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🗃️lost-layout/🟦️.ts";

const source = resolve(process.env.HOME!, ".codex/sessions/2026/12/20/rollout-2026-12-20T03-08-07-01a29134-d093-7111-9a48-6cde76ef5393.jsonl");
const original = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/funded-retirement-interface-2026-12-20.md";
const expected = "c1bd608824ab219859d6366149c1cc453255b517e131e2d6efd1bd0e006b1e75";
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
let line = 0, text: string | undefined;
for await (const value of createInterface({input: createReadStream(source), crlfDelay: Infinity})) {
  if (++line === 6584) {text = JSON.parse(value).payload.item.result.content[0].text; break;}
}
if (typeof text !== "string" || hash(Buffer.from(text, "utf8")) !== expected) throw Error("Session content does not match the recorded digest");
const lost = resolve(process.cwd(), ".cache/f/lost");
let hlc: string;
for (;;) {
  hlc = `${Date.now()}-${String(randomInt(1_000_000)).padStart(6, "0")}-g1-m18`;
  try {await mkdir(resolve(lost, lostLocationV1(hlc, original).folder)); break;} catch (error) {if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;}
}
const copy = await lostKeepV1(lost, hlc, original, "g1-m18", {text});
const actual = hash(await readFile(copy));
if (actual !== expected) throw Error("Recovered content failed verification");
console.log(JSON.stringify({original, expected, actual, copy, state: "preserved"}));
