import {createHash, randomInt} from "node:crypto";
import {mkdir, readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {lostKeepV1, lostLocationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🗃️lost-layout/🟦️.ts";

const digests = new Set([
  "35b34a1feabe78783c2f2fed07692b4aafbdeef19588e5336960b8ce740482a7",
  "11e0e117cc0e6c41862cc7ca1a56aa6a7ec66c1cf543d6a7f64223d4991bf346",
  "dd883c7e61178ae9aaf36d7dbaddcf8ff1a96bf26414ec074dbe13edb166c9a7",
  "acf9eade623e5d8deac4158c07f735a493cb0a3b8bad71b8a46b6f3ee00a7efb",
  "32ce64e6e625c390b612d136b815e250d592efd18d70393b0703d37fc0649750",
  "3510e6e058c3f755c87c2d6badf8da01e521b84a6d74ffae4428c06834584b2b",
  "c39940e5a196d94d144ea608cf218cf109213afb27a05e637e67986e37af04e2",
  "b6c14075bbfea4276241a750a0e98fd971a739e2c316c1379cb944159cfbc24e",
  "52285eef24bf464cebc7ccf75038ad242129e29d6b695128a785170e56ef73ac",
  "ac63ff167f550730f20f96856b705e06ca787d94690e4d7adff8cf635aedec23",
  "2b5ba0792d2d48d7211affd7dea4f8b70568b6b2c55894ea3fbc7acabb0f801c",
]);
const root = process.cwd(), lost = resolve(root, ".cache/f/lost"), hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const rows = (await readFile(resolve(root, ".cache/f/unpublished-edits.jsonl"), "utf8")).trim().split("\n").map(line => JSON.parse(line));
const seen = new Set<string>();
for (const row of rows) {
  const expected = row.local?.sha256, path = row.path;
  if (!digests.has(expected) || seen.has(expected) || typeof path !== "string") continue;
  seen.add(expected);
  const bytes = await readFile(resolve(root, path)).catch(() => undefined);
  if (bytes === undefined || hash(bytes) !== expected) {console.log(JSON.stringify({path, expected, state: "changed-or-missing"})); process.exitCode = 1; continue;}
  const text = bytes.toString("utf8");
  if (!Buffer.from(text, "utf8").equals(bytes)) {console.log(JSON.stringify({path, expected, state: "non-utf8"})); process.exitCode = 1; continue;}
  let hlc: string;
  for (;;) {
    hlc = `${Date.now()}-${String(randomInt(1_000_000)).padStart(6, "0")}-g1-m18`;
    try {await mkdir(resolve(lost, lostLocationV1(hlc, path).folder)); break;} catch (error) {if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;}
  }
  const copy = await lostKeepV1(lost, hlc, path, "g1-m18", {text});
  const actual = hash(await readFile(copy));
  console.log(JSON.stringify({path, expected, actual, copy, state: actual === expected ? "preserved" : "mismatch"}));
  if (actual !== expected) process.exitCode = 1;
}
if (seen.size !== digests.size) {console.error(`Ledger contained ${seen.size} of ${digests.size} requested versions`); process.exitCode = 1;}
