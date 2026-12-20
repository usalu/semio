import {createHash, randomInt} from "node:crypto";
import {mkdir, readFile, readdir} from "node:fs/promises";
import {resolve, sep} from "node:path";
import {lostKeepV1, lostLocationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🗃️lost-layout/🟦️.ts";

const root = process.cwd(), lost = resolve(root, ".cache/f/lost"), hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex"), kept = new Set<string>();
for (const folder of await readdir(lost, {withFileTypes: true})) {
  if (!folder.isDirectory()) continue;
  try {
    const dir = resolve(lost, folder.name), record = JSON.parse(await readFile(resolve(dir, ".lost.json"), "utf8"));
    if (typeof record.name !== "string" || typeof record.sha256 !== "string" || record.name.includes("/") || record.name.includes("\\")) continue;
    const bytes = await readFile(resolve(dir, record.name));
    if (bytes.length === record.bytes && hash(bytes) === record.sha256) kept.add(record.sha256);
  } catch {}
}
const rows = (await readFile(resolve(root, ".cache/f/unpublished-edits.jsonl"), "utf8")).trim().split("\n").map(line => JSON.parse(line)), seen = new Set<string>();
for (const row of rows) {
  const expected = row.local?.sha256, path = row.path;
  if (typeof expected !== "string" || typeof path !== "string" || !/^[0-9a-f]{64}$/.test(expected)) continue;
  const key = `${path}\n${expected}`;
  if (seen.has(key)) continue;
  seen.add(key);
  if (kept.has(expected)) continue;
  const absolute = resolve(root, path);
  if (!absolute.startsWith(root + sep)) {console.log(JSON.stringify({path, expected, state: "outside-worktree"})); process.exitCode = 1; continue;}
  const bytes = await readFile(absolute).catch(() => undefined);
  if (bytes === undefined || hash(bytes) !== expected) continue;
  const text = bytes.toString("utf8");
  if (!Buffer.from(text, "utf8").equals(bytes)) {console.log(JSON.stringify({path, expected, state: "non-utf8"})); process.exitCode = 1; continue;}
  let hlc: string;
  for (;;) {
    hlc = `${Date.now()}-${String(randomInt(1_000_000)).padStart(6, "0")}-g1-m18`;
    try {await mkdir(resolve(lost, lostLocationV1(hlc, path).folder)); break;} catch (error) {if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;}
  }
  const copy = await lostKeepV1(lost, hlc, path, "g1-m18", {text}), actual = hash(await readFile(copy));
  console.log(JSON.stringify({path, expected, actual, copy, state: actual === expected ? "preserved" : "mismatch"}));
  if (actual === expected) kept.add(expected); else process.exitCode = 1;
}
console.log(JSON.stringify({ledgerRows: rows.length, distinctPathVersions: seen.size, verifiedRecoveryDigests: kept.size}));
